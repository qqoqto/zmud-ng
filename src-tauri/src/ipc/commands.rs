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

/// 視窗大小變化 → 送 NAWS 子協商給伺服器,讓 KK 知道我們的視窗多大
#[tauri::command]
pub async fn mud_resize(
    cols: u16,
    rows: u16,
    state: State<'_, AppState>,
) -> Result<(), String> {
    tracing::debug!("resize {}x{}", cols, rows);
    let guard = state.session.lock().await;
    if let Some(session) = guard.as_ref() {
        if let Err(e) = session.send_naws(cols, rows).await {
            tracing::debug!("send_naws failed (non-fatal): {}", e);
        }
    }
    Ok(())
}
