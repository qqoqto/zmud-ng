//! zMUD-NG main library entry.
//!
//! 模組結構:
//! - `telnet`     Telnet 協議實作(IAC、編碼轉換、連線管理)
//! - `trigger`    觸發器引擎(Phase 2 才會充實)
//! - `scripting`  腳本引擎
//!     - `zmud`   zMUD `#命令` 直譯器(Phase 2)
//!     - `lua`    Lua 引擎與 Mudlet API 相容層(Phase 3)
//! - `db`         SQLite 角色資料庫(Phase 4)
//! - `ipc`        Tauri command 注冊與事件推送

pub mod telnet;
pub mod trigger;
pub mod scripting;
pub mod db;
pub mod ipc;

use std::sync::Arc;
use tokio::sync::Mutex;
use tracing_subscriber::EnvFilter;

use crate::telnet::TelnetSession;

/// 全域應用狀態。
///
/// Phase 1 W1 階段只有一個 telnet session。Phase 4 改成多 session(多 tab)。
pub struct AppState {
    pub session: Arc<Mutex<Option<TelnetSession>>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            session: Arc::new(Mutex::new(None)),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,zmud_ng_lib=debug")),
        )
        .init();

    tracing::info!("zMUD-NG starting...");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            ipc::commands::mud_connect,
            ipc::commands::mud_disconnect,
            ipc::commands::mud_send,
            ipc::commands::mud_resize,
        ])
        .run(tauri::generate_context!())
        .expect("error while running zMUD-NG");
}
