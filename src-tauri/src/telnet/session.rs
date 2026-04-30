//! Telnet 連線管理。
//!
//! `TelnetSession` 代表一個活躍的 MUD 連線。它包含:
//! - tokio TCP socket
//! - IAC 處理器
//! - 編碼解/編碼器
//! - 用於 IPC 推送的 channel
//!
//! 設計重點:
//! - 讀取與寫入分兩個 tokio task,互不阻塞
//! - 讀取 task 把處理過的 UTF-8 文字透過 Tauri event 推給前端
//! - 讀取 task 偵測到 IAC 協商回應時,透過內部 channel 把 raw bytes 送給寫入 task
//! - 讀取 task 偵測 ECHO 切換時,透過 `mud:echo` 事件通知前端切換密碼模式
//! - 寫入 task 從 channel 收到 UTF-8 命令、編碼後送出
//! - 連線時主動 WILL NAWS、WILL CHARSET(讓伺服器知道我們的視窗大小與編碼)

use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{mpsc, Mutex};
use tauri::{AppHandle, Emitter};

use super::encoding::{MudEncoding, StreamDecoder, StreamEncoder};
use super::negotiation::IacProcessor;

const READ_BUFFER_SIZE: usize = 4096;
const WRITE_CHANNEL_CAPACITY: usize = 64;

// Telnet IAC 字元
const IAC: u8 = 0xFF;
const SB: u8 = 0xFA;
const SE: u8 = 0xF0;
const WILL: u8 = 0xFB;
const OPT_NAWS: u8 = 0x1F;
const OPT_CHARSET: u8 = 0x2A;
const CHARSET_REQUEST: u8 = 0x01;

#[derive(Debug, thiserror::Error)]
pub enum TelnetError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("not connected")]
    NotConnected,
    #[error("connection closed")]
    Closed,
}

/// 寫入 channel 的訊息分兩種:
/// - `User`:使用者輸入(UTF-8),走 encoder
/// - `Raw`:原始 bytes(IAC 回應、NAWS 子協商等),不走 encoder
#[derive(Debug)]
enum WriteMessage {
    User(Vec<u8>),
    Raw(Vec<u8>),
}

pub struct TelnetSession {
    tx: mpsc::Sender<WriteMessage>,
    _shutdown: tokio::sync::oneshot::Sender<()>,
    pub host: String,
    pub port: u16,
    pub encoding: MudEncoding,
}

impl TelnetSession {
    /// 建立連線。成功後啟動讀寫 task,並主動聲明 WILL NAWS / WILL CHARSET。
    pub async fn connect(
        host: String,
        port: u16,
        encoding: MudEncoding,
        app: AppHandle,
    ) -> Result<Self, TelnetError> {
        let stream = TcpStream::connect((host.as_str(), port)).await?;
        stream.set_nodelay(true)?;
        tracing::info!("telnet connected to {}:{} ({:?})", host, port, encoding);

        let (read_half, write_half) = stream.into_split();
        let (tx, rx) = mpsc::channel::<WriteMessage>(WRITE_CHANNEL_CAPACITY);
        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
        let shutdown_rx = Arc::new(Mutex::new(Some(shutdown_rx)));

        let app_read = app.clone();
        let tx_for_read = tx.clone();
        tokio::spawn(read_loop(
            read_half,
            encoding,
            app_read,
            tx_for_read,
            shutdown_rx.clone(),
        ));
        tokio::spawn(write_loop(write_half, encoding, rx));

        let session = Self {
            tx,
            _shutdown: shutdown_tx,
            host,
            port,
            encoding,
        };

        // 連線成功 → 主動聲明能力
        // WILL NAWS:我們會送視窗大小
        let _ = session.send_raw(vec![IAC, WILL, OPT_NAWS]).await;
        // WILL CHARSET:我們可以協商編碼(伺服器若 DO,我們再送目標編碼名)
        let _ = session.send_raw(vec![IAC, WILL, OPT_CHARSET]).await;
        // 預設視窗大小 80x24,前端 resize 後會更新
        let _ = session.send_naws(80, 24).await;

        Ok(session)
    }

    /// 送出使用者輸入(UTF-8),自動加 \r\n。
    pub async fn send(&self, input: &str) -> Result<(), TelnetError> {
        let mut payload = input.as_bytes().to_vec();
        payload.extend_from_slice(b"\r\n");
        self.tx
            .send(WriteMessage::User(payload))
            .await
            .map_err(|_| TelnetError::Closed)?;
        Ok(())
    }

    /// 送出原始 bytes(IAC 回應、子協商)。
    pub async fn send_raw(&self, bytes: Vec<u8>) -> Result<(), TelnetError> {
        self.tx
            .send(WriteMessage::Raw(bytes))
            .await
            .map_err(|_| TelnetError::Closed)?;
        Ok(())
    }

    /// 送 NAWS 子協商,告訴伺服器我們的視窗有多大(欄 × 行)。
    ///
    /// 格式:`IAC SB NAWS <cols_hi> <cols_lo> <rows_hi> <rows_lo> IAC SE`
    /// 任何 byte 等於 0xFF(IAC)時要 escape 成 0xFF 0xFF。
    pub async fn send_naws(&self, cols: u16, rows: u16) -> Result<(), TelnetError> {
        let mut buf = Vec::with_capacity(12);
        buf.extend_from_slice(&[IAC, SB, OPT_NAWS]);
        for byte in [
            (cols >> 8) as u8,
            (cols & 0xff) as u8,
            (rows >> 8) as u8,
            (rows & 0xff) as u8,
        ] {
            if byte == IAC {
                buf.push(IAC);
                buf.push(IAC);
            } else {
                buf.push(byte);
            }
        }
        buf.extend_from_slice(&[IAC, SE]);
        tracing::debug!("send NAWS {}x{}", cols, rows);
        self.send_raw(buf).await
    }

    /// 送 CHARSET 子協商回應(REQUEST = 我們提議使用某個編碼)。
    /// 在伺服器送來 DO CHARSET 之後呼叫。
    #[allow(dead_code)]
    pub async fn send_charset_request(&self, charset_name: &str) -> Result<(), TelnetError> {
        let mut buf = Vec::with_capacity(charset_name.len() + 8);
        buf.extend_from_slice(&[IAC, SB, OPT_CHARSET, CHARSET_REQUEST, b' ']);
        buf.extend_from_slice(charset_name.as_bytes());
        buf.extend_from_slice(&[IAC, SE]);
        self.send_raw(buf).await
    }
}

async fn read_loop(
    mut read_half: OwnedReadHalf,
    encoding: MudEncoding,
    app: AppHandle,
    write_tx: mpsc::Sender<WriteMessage>,
    shutdown: Arc<Mutex<Option<tokio::sync::oneshot::Receiver<()>>>>,
) {
    let mut buf = vec![0u8; READ_BUFFER_SIZE];
    let mut iac = IacProcessor::new();
    let mut decoder = StreamDecoder::new(encoding);

    let mut shutdown_rx = shutdown.lock().await.take();

    loop {
        tokio::select! {
            biased;
            _ = async {
                if let Some(rx) = shutdown_rx.as_mut() {
                    let _ = rx.await;
                }
            }, if shutdown_rx.is_some() => {
                tracing::info!("read_loop: shutdown signal received");
                break;
            }
            read_result = read_half.read(&mut buf) => {
                match read_result {
                    Ok(0) => {
                        tracing::info!("read_loop: connection closed by peer");
                        let _ = app.emit("mud:status", "disconnected");
                        break;
                    }
                    Ok(n) => {
                        let raw = &buf[..n];
                        tracing::trace!("read {} bytes", n);

                        let iac_result = iac.feed(raw);

                        if !iac_result.responses.is_empty() {
                            tracing::debug!("iac responses: {:?}", iac_result.responses);
                            if write_tx
                                .send(WriteMessage::Raw(iac_result.responses))
                                .await
                                .is_err()
                            {
                                tracing::warn!("write channel closed");
                            }
                        }

                        if iac_result.got_will_echo {
                            tracing::info!("server WILL ECHO → password mode");
                            let _ = app.emit("mud:echo", false);
                        }
                        if iac_result.got_wont_echo {
                            tracing::info!("server WONT ECHO → normal mode");
                            let _ = app.emit("mud:echo", true);
                        }

                        let text = decoder.decode(&iac_result.clean);

                        if !text.is_empty() {
                            if let Err(e) = app.emit("mud:output", &text) {
                                tracing::error!("emit mud:output failed: {}", e);
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("read error: {}", e);
                        let _ = app.emit("mud:status", "disconnected");
                        break;
                    }
                }
            }
        }
    }

    let tail = decoder.finish();
    if !tail.is_empty() {
        let _ = app.emit("mud:output", &tail);
    }
}

async fn write_loop(
    mut write_half: OwnedWriteHalf,
    encoding: MudEncoding,
    mut rx: mpsc::Receiver<WriteMessage>,
) {
    let mut encoder = StreamEncoder::new(encoding);

    while let Some(msg) = rx.recv().await {
        let bytes = match msg {
            WriteMessage::User(payload) => match std::str::from_utf8(&payload) {
                Ok(s) => encoder.encode(s),
                Err(_) => {
                    tracing::warn!("user payload not valid UTF-8, sending raw");
                    payload
                }
            },
            WriteMessage::Raw(payload) => payload,
        };

        if let Err(e) = write_half.write_all(&bytes).await {
            tracing::error!("write error: {}", e);
            break;
        }
        if let Err(e) = write_half.flush().await {
            tracing::error!("flush error: {}", e);
            break;
        }
    }

    tracing::info!("write_loop ended");
}
