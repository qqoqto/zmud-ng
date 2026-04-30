//! 觸發器引擎。
//!
//! Phase 2 才會實作。此檔案僅為模組占位。
//!
//! 規劃:
//! - 用 `regex::RegexSet` 一次比對所有正則,O(1) 而非 O(n)
//! - 觸發器表分群組,可整批 enable/disable
//! - 命中後在 Rust 端直接呼叫 mlua,不跨 IPC
//! - 與主緩衝區共享「current line」狀態(供 selectCurrentLine 用)
