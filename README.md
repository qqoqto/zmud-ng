# zMUD-NG

> zMUD 4.62 的圖形化編輯器 UI + Mudlet 的 Lua 腳本能力,用 Tauri 2 + Rust + xterm.js 重生。

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Status](https://img.shields.io/badge/status-Phase%201%20W1-orange)]()

## 這是什麼

一個現代化、高效能、跨平台的 MUD 客戶端,專為中文 MUD(尤其 BIG5 編碼)設計。在 UI 與操作邏輯上致敬經典 zMUD 4.62,但底層採用 Rust 重寫,效能對標 WinTin++,並原生支援 BIG5/UTF-8、Windows IME 中文輸入、Mudlet API 相容(讓既有 Lua bot 能直接搬過來)。

## 為什麼

兩大老牌 MUD 客戶端各自有解不掉的弱項:

| 痛點 | zMUD 4.62 | Mudlet |
|------|-----------|--------|
| 效能 | RichEdit 在大量文字捲動時 lag | 良好 |
| 編碼支援 | 單位元組假設,BIG5 易亂碼 | 良好 |
| IME 處理 | 在現代 Windows 有相容性問題 | 一般 |
| 維護狀態 | 2002 年停止 | 持續 |
| 圖形化編輯器 | **業界標竿** | 介面冗長 |
| 腳本語言 | `#命令`,寫不出複雜 bot | **完整 Lua,可寫複雜 bot** |

zMUD-NG 取兩者長處、補兩者短處。

## 設計目標

- **效能**:文字吞吐 ≥ 500 行/秒、啟動 ≤ 1.5 秒、安裝包 ≤ 25MB
- **中文**:BIG5/UTF-8/GB2312 自動偵測 + 自繪 IME 候選窗
- **相容**:Mudlet API 子集相容,既有 Lua bot 搬移阻力最小
- **跨平台**:Windows / macOS / Linux

## 目前狀態

**Phase 1 W1 進行中**:Telnet 連線 + xterm.js 整合 + BIG5 解碼

完整時程見 [docs/PRD.md](docs/PRD.md) 第 9 章。

## 開發環境需求

- Rust 1.80+(`rustup`)
- Node.js 20 LTS
- pnpm(`npm i -g pnpm`)
- Windows 11 主開發,macOS / Linux 為次要驗證

## 快速開始

```bash
# 安裝依賴
pnpm install

# 開發模式(會同時跑前端 dev server + Tauri 視窗)
pnpm tauri dev

# 打包 release
pnpm tauri build
```

## 文件

- [docs/PRD.md](docs/PRD.md) — 產品需求文件 v1.1
- [docs/architecture.md](docs/architecture.md) — 架構設計(待寫)
- [docs/mudlet-api-compat.md](docs/mudlet-api-compat.md) — Mudlet API 相容對照(待寫)
- [docs/scripting-reference.md](docs/scripting-reference.md) — zMUD 腳本相容對照(待寫)

## 測試金標準

Phase 3 結束的硬驗收基準是 [tests/fixtures/](tests/fixtures/) 內四件組能在 zMUD-NG 上零修改執行:

1. `eira_v27.lua` — Eira 自動 castall + 打怪腳本
2. `auto_create_windows.lua` — 連線時自動建立子視窗
3. `tell_capture.json` — Tell擷取觸發器
4. `look_timer.json` — 每 60 秒 send 一次 `look`

## 授權

MIT — 見 [LICENSE](LICENSE)

## 致謝

- **zMUD** by Zugg Software — UI 設計典範
- **Mudlet** 開發團隊 — Lua API 設計與物件分類體系
- **TinTin++** by Igor van den Hoven — 效能標竿

zMUD-NG 與上述專案均無官方關聯,僅為使用者重新實作的致敬作品。
