//! Lua 引擎與 Mudlet API 相容層(Phase 3)。
//!
//! 子模組規劃:
//! - `api_a_core`:A 類 API(send / tempTimer / tempTrigger / cecho / matches 等 18 個)
//! - `api_b_window`:B 類 — 子視窗(openUserWindow、createMiniConsole)
//! - `api_b_buffer`:B 類 — 主緩衝區操作(selectCurrentLine、copy、appendBuffer)
//! - `api_b_event`:B 類 — 事件系統(registerAnonymousEventHandler、sysConnectionEvent)
//!
//! 設計決策:Lua 5.1(mlua feature `lua51`),與 Mudlet 一致,確保現有 bot 相容。
