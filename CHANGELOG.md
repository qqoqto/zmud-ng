# Changelog

所有顯著變更都會記在此。

格式遵循 [Keep a Changelog](https://keepachangelog.com/zh-TW/1.1.0/),
版本號遵循 [Semantic Versioning](https://semver.org/lang/zh-TW/)。

## [Unreleased]

### Phase 1 W1 — 進行中

#### Added
- 專案骨架(Tauri 2 + Rust + React + TypeScript)
- Telnet 連線管理(tokio 非同步)
- IAC 協議處理器(WILL/WONT/DO/DONT 全拒絕策略)
- 編碼轉換層(BIG5 / UTF-8 / GB18030,流式解碼)
- xterm.js 整合(WebGL renderer)
- 命令列(歷史、上下鍵、IME 支援)
- 連線對話框
- 測試金標準四件組 fixtures
- GitHub Actions CI(三平台:Windows / macOS / Linux)
- PRD v1.1
- SETUP 文件

#### Phase 1 W1 待補
- NAWS 視窗大小協商
- IAC 回應的雙向通道(目前 read_loop 偵測到 IAC 但無法送回應)
- 編碼自動偵測(目前只支援手動選擇)
- 自繪 IME 候選窗(目前用 WebView 原生)
- icon 檔(首次 build 前必須補)
