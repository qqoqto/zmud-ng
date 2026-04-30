//! Tauri IPC 命令。
//!
//! 前端透過 `invoke('mud_xxx', ...)` 呼叫這些函式。
//!
//! 命名規約:`mud_<動作>`,動詞用現在式。

pub mod commands;

pub use commands::*;
