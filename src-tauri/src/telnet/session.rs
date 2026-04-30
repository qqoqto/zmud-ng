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
//! - 寫入 task 從 channel 收到 UTF-8 命令、編碼後送出
//! - 連線結束(對方關閉、本地呼叫 disconnect)時,兩個 task 都優雅退出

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

#[derive(Debug, thiserror::Error)]
pub enum TelnetError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("not connected")]
    NotConnected,
    #[error("connection closed")]
    Closed,
}

pub struct TelnetSession {
    /// 寫入 channel:把要送給伺服器的 UTF-8 字串丟進去
    tx: mpsc::Sender<Vec<u8>>,
    /// 終止訊號:drop 時通知讀寫 task 退出
    _shutdown: tokio::sync::oneshot::Sender<()>,
    pub host: String,
    pub port: u16,
    pub encoding: MudEncoding,
}

impl TelnetSession {
    /// 建立連線。成功後啟動讀寫 task。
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
        let (tx, rx) = mpsc::channel::<Vec<u8>>(WRITE_CHANNEL_CAPACITY);
        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
        let shutdown_rx = Arc::new(Mutex::new(Some(shutdown_rx)));

        // 讀取 task
        let app_read = app.clone();
        tokio::spawn(read_loop(read_half, encoding, app_read, shutdown_rx.clone()));

        // 寫入 task
        tokio::spawn(write_loop(write_half, encoding, rx));

        Ok(Self {
            tx,
            _shutdown: shutdown_tx,
            host,
            port,
            encoding,
        })
    }

    /// 送出使用者輸入(UTF-8)。
    ///
    /// 自動加上 `\r\n`(MUD 通用換行)。
    pub async fn send(&self, input: &str) -> Result<(), TelnetError> {
        let mut payload = input.as_bytes().to_vec();
        payload.extend_from_slice(b"\r\n");
        self.tx.send(payload).await.map_err(|_| TelnetError::Closed)?;
        Ok(())
    }

    /// 送出原始 bytes(供 IAC 回應用)。
    #[allow(dead_code)]
    pub async fn send_raw(&self, bytes: Vec<u8>) -> Result<(), TelnetError> {
        self.tx.send(bytes).await.map_err(|_| TelnetError::Closed)?;
        Ok(())
    }
}

async fn read_loop(
    mut read_half: OwnedReadHalf,
    encoding: MudEncoding,
    app: AppHandle,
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

                        // 1. 剝離 IAC
                        let iac_result = iac.feed(raw);

                        // 2. 處理 IAC 回應(NAWS 等)— 但我們現在沒有寫入端的引用,
                        //    Phase 1 W2 再加上「把 responses 透過另一個 channel 送回 write_loop」
                        if !iac_result.responses.is_empty() {
                            tracing::debug!("iac responses: {:?}", iac_result.responses);
                            // TODO Phase 1 W2: send via response_tx
                        }

                        // 3. 解碼成 UTF-8
                        let text = decoder.decode(&iac_result.clean);

                        // 4. 推給前端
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

    // 收尾:處理還在 decoder buffer 裡的 bytes
    let tail = decoder.finish();
    if !tail.is_empty() {
        let _ = app.emit("mud:output", &tail);
    }
}

async fn write_loop(
    mut write_half: OwnedWriteHalf,
    encoding: MudEncoding,
    mut rx: mpsc::Receiver<Vec<u8>>,
) {
    let mut encoder = StreamEncoder::new(encoding);

    while let Some(payload) = rx.recv().await {
        // 判斷 payload 是否已經是編碼好的 bytes(IAC 回應),還是 UTF-8 命令
        // 簡單規則:有效 UTF-8 → 編碼後送;否則直接送(原始 bytes)
        let bytes = if let Ok(s) = std::str::from_utf8(&payload) {
            encoder.encode(s)
        } else {
            payload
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
