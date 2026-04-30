//! Tauri 命令的實作。

use tauri::{AppHandle, State};

use crate::telnet::encoding::MudEncoding;
use crate::telnet::TelnetSession;
use crate::AppState;

#[tauri::command]
pub async fn mud_connect(
    host: String,
    port: u16,
    encoding: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    let enc = MudEncoding::from_str(&encoding)
        .ok_or_else(|| format!("unsupported encoding: {}", encoding))?;

    // 如果已經有 session,先斷開
    {
        let mut guard = state.session.lock().await;
        if guard.is_some() {
            *guard = None;
        }
    }

    let session = TelnetSession::connect(host.clone(), port, enc, app)
        .await
        .map_err(|e| format!("connect failed: {}", e))?;

    let mut guard = state.session.lock().await;
    *guard = Some(session);

    Ok(())
}

#[tauri::command]
pub async fn mud_disconnect(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.session.lock().await;
    *guard = None;
    Ok(())
}

#[tauri::command]
pub async fn mud_send(input: String, state: State<'_, AppState>) -> Result<(), String> {
    let guard = state.session.lock().await;
    let session = guard.as_ref().ok_or_else(|| "not connected".to_string())?;
    session
        .send(&input)
        .await
        .map_err(|e| format!("send failed: {}", e))?;
    Ok(())
}

/// 通知後端視窗大小變化(Phase 1 W2 才會實際送 NAWS)。
#[tauri::command]
pub async fn mud_resize(
    cols: u16,
    rows: u16,
    _state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::debug!("resize {}x{}", cols, rows);
    // TODO: 送 IAC SB NAWS ... IAC SE
    Ok(())
}
