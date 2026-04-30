//! Telnet 協議實作。
//!
//! 設計目標:
//! - 處理 IAC、GA、EOR、NAWS、NEW-ENVIRON、TTYPE、CHARSET 子協議
//! - 編碼轉換層(BIG5 ↔ UTF-8)在這層完成,送出去給上層的就已經是 UTF-8
//! - 用 tokio 非同步 socket,讀取與寫入分離
//! - 不在這層做觸發器比對,只負責「乾淨的文字流」+「協議事件」
//!
//! Phase 1 W1 範圍:
//! - 基本 TCP 連線
//! - IAC 序列剝離(不亂解讀,先全部吞掉)
//! - BIG5 解碼
//! - GA / EOR 視為換行邊界
//!
//! Phase 1 W2 加上:
//! - NAWS(視窗大小協商)
//! - CHARSET(讓伺服器知道我們用 BIG5)
//! - 編碼自動偵測

pub mod negotiation;
pub mod encoding;
pub mod session;

pub use session::TelnetSession;
