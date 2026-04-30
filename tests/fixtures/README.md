# 測試金標準四件組

這裡放的四份檔案是 **Phase 3 結束的硬驗收基準**。

zMUD-NG Phase 3 (W4~W5) 結束時,以下測試**必須全綠**:

```bash
cargo test --test compat
```

## 四件組

### 1. `eira_v27.lua`

阿貝在 Mudlet 上的 Eira 自動 castall + 打怪腳本。

**使用 API**(全為 A 類):
- `send`、`tempTimer`、`killTimer`、`tempTrigger`、`tempRegexTrigger`、`killTrigger`
- `enableTimer("look")`、`disableTimer("look")`
- `cecho`、`matches`、`line`
- 標準 Lua:`pcall`、`tonumber`、`table.insert`、`ipairs`

**驗收**:載入 → 呼叫 `startEiraBot()` → 模擬戰鬥訊息 → phase 0~10 正確推進。

### 2. `auto_create_windows.lua`

連線時自動建立三個浮動子視窗。

**使用 API**(全為 B 類):
- `registerAnonymousEventHandler("sysConnectionEvent", ...)`
- `openUserWindow(name)`

**驗收**:模擬 `sysConnectionEvent` → 三個 UserWindow 出現。

### 3. `tell_capture.json`

私聊/廣播訊息分流到 `Tell訊息` 視窗的觸發器。

**使用 API**(B 類為主):
- `cecho(window_name, text)` — 雙參數版,寫入子視窗
- `selectCurrentLine()`
- `copy()`
- `appendBuffer(window_name)`
- `os.date()` — 標準 Lua

**驗收**:餵入「某某告訴你: ...」訊息 → `Tell訊息` 視窗有帶時間戳的內容。

### 4. `look_timer.json`

GUI 具名計時器,預設 disabled,由 Eira v27 控制 enable/disable。

**驗收**:
- 載入後呼叫 `enableTimer("look")` → 每 60 秒 send 一次 `look`
- 呼叫 `disableTimer("look")` → 停止 send

## 為何這四件是金標準

這四件涵蓋了:
- 動態觸發器(`tempTrigger`)
- 動態計時器(`tempTimer`)
- 具名計時器(`enableTimer` / `disableTimer`)
- 子視窗(`openUserWindow`)
- 主緩衝區操作(`selectCurrentLine`、`copy`、`appendBuffer`)
- 內建事件(`sysConnectionEvent`)
- 雙參數 `cecho`
- 正則觸發 + 捕獲群(`matches[N]`)

只要這四件能跑,Mudlet API 相容層的 A + B 類就**穩了**。
