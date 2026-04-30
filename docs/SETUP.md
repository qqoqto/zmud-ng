# SETUP — 第一次跑起來

從零到能 `pnpm tauri dev` 開出視窗的步驟。

## 必備工具

### 1. Rust 1.80+

```powershell
# Windows: 從 https://rustup.rs/ 下載 rustup-init.exe 執行
# 或:
winget install --id Rustlang.Rustup
```

裝完後重開 PowerShell,確認:
```powershell
rustc --version  # >= 1.80.0
cargo --version
```

### 2. Node.js 20 LTS + pnpm

```powershell
winget install OpenJS.NodeJS.LTS
npm i -g pnpm
```

確認:
```powershell
node --version   # >= 20.0.0
pnpm --version   # >= 9.0.0
```

### 3. Microsoft C++ Build Tools(Tauri 必需)

- 從 https://visualstudio.microsoft.com/visual-cpp-build-tools/ 下載安裝
- 安裝時勾選「使用 C++ 的桌面開發」
- 必須有 MSVC v143 + Windows 11 SDK

### 4. WebView2 Runtime

Win11 內建。Win10 需手動裝:https://developer.microsoft.com/microsoft-edge/webview2/

## 安裝相依

在專案目錄:

```powershell
cd D:\Projects\zmud-ng
pnpm install
```

第一次跑會花 5~10 分鐘下載 npm 套件。

## 產生 icon 檔(首次必做)

icon 沒檔會編譯失敗。先放任意 PNG 進去:

```powershell
# 找一張任意 1024x1024 PNG,例如從 https://github.com/identicons/zmud-ng.png 抓
# 放到專案根目錄,叫做 icon-source.png

pnpm tauri icon icon-source.png
```

這會自動產生 `src-tauri/icons/` 下所有需要的格式。

## 跑起來!

```powershell
pnpm tauri dev
```

第一次會花 3~5 分鐘編譯 Rust 端(下次增量編譯就快了)。

成功的話會跳出一個視窗,顯示:
```
=== zMUD-NG v0.1.0 ===

Phase 1 W1 開發版 — Telnet + 中文支援建構中
點選右上角「連線」開始。
```

## 試連 KK

點右上角「連線」→ 預設已填 `kk.muds.idv.tw:4000` + BIG5 → 按連線。

如果一切正常,你應該會看到 KK 的歡迎訊息(中文不亂碼)。

## 常見問題

### 編譯時 mlua 卡住

`mlua` 包含 vendored Lua 5.1 原始碼,首次編譯需要 C 編譯器。確認步驟 3 的 MSVC 已裝。

### `cargo build` 失敗 with `link.exe not found`

MSVC 環境變數沒注入。改開「x64 Native Tools Command Prompt for VS」再執行。

### Tauri dev 跑起來但白屏

打開 DevTools(右鍵 → Inspect)看 console 錯誤。最常見是前端編譯失敗,看 terminal 訊息。

### IME 中文輸入不會顯示

Phase 1 W1 暫時直接用 WebView 內建 IME(會有候選窗位置問題)。Phase 1 W2 才會做自繪候選窗。如果完全無法輸入,先用 Win+Space 切到英文鍵盤試打字確認連線正常。

### 連線後馬上斷

最可能是 KK 對 IAC 協商沒收到回應就 timeout。Phase 1 W2 會做 NAWS 等基本協商。目前的 W1 版本走「全拒絕」策略,大部分 MUD 能接受,但 KK 可能比較嚴格。

## 開發循環

```powershell
# 改前端 (TypeScript / React)         → Vite 自動 hot reload
# 改 Rust                              → Tauri 自動重啟
# 改 src-tauri/tauri.conf.json 或 Cargo.toml → 手動 Ctrl+C 後重跑
```
