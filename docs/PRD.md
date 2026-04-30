# zMUD-NG 產品需求文件 (PRD)

| 項目 | 內容 |
|------|------|
| 專案代號 | zmud-ng |
| 版本 | **v1.1** |
| 作者 | 阿貝 (qqoqto) |
| 日期 | 2026-04-30 |
| 儲存庫 | `qqoqto/zmud-ng`(待建立) |
| 本機路徑 | `D:\Projects\zmud-ng` |
| 主要驗證目標 | KK 萬王之王 (`kk.muds.idv.tw:4000`, BIG5) |
| 測試金標準 | Eira v27 + 自動建立擷取視窗 + Tell擷取 + look timer 四件組 |

## v1.1 修訂摘要(相較 v1.0)

1. 產品定位精準化:**「zMUD 的圖形化編輯器 UI + Mudlet 的 Lua 腳本能力」**
2. Lua 引擎從 Phase 4 加分項升為 **Phase 3 必做**
3. 新增 **Mudlet API 相容層** 章節,A/B/C 三類分明
4. 新增 **MiniConsole / UserWindow** 子視窗系統章節
5. 新增 **主緩衝區操作 API** 章節
6. 新增 **內建事件系統**(`sysConnectionEvent` 等)章節
7. 新增 **路徑系統**(zMUD `.spider` 招牌功能)章節
8. 三類物件編輯器(Trigger/Alias/Timer)統一採用 **Command + Lua 雙模式**設計
9. 物件編輯器 UI 結構參考 Mudlet 10 大分類(Triggers/Aliases/Scripts/Timers/Keys/Variables/Buttons/Errors/Statistics/Debug)
10. Phase 3 從 1 週延長為 **2 週**(W3~W4),總時程 7 週
11. Phase 3 驗收標準改為「測試金標準四件組能跑」

---

## 1. 產品定義

### 1.1 一句話說明

zMUD-NG 結合了 **zMUD 4.62 的圖形化編輯器 UI** 與 **Mudlet 的 Lua 腳本能力**,在現代化的 **Tauri 2 + Rust + xterm.js** 架構上重生,效能對標 WinTin++,原生支援 BIG5 中文編碼與 Windows IME。

### 1.2 為什麼要做

兩大老牌客戶端各自有解不掉的弱項:

| 痛點 | zMUD 4.62 | Mudlet |
|------|-----------|--------|
| 效能 | RichEdit 控制項在大量文字捲動時會 lag | 良好 |
| 編碼支援 | 單位元組假設,BIG5 易亂碼 | 良好 |
| IME 處理 | 在現代 Windows 有相容性問題 | 一般 |
| 維護狀態 | 2002 年停止 | 持續維護 |
| 圖形化編輯器 | **業界標竿,簡潔好用** | 列表 + 大塊編輯區,介面冗長 |
| 腳本語言 | `#命令`,寫不出複雜 bot | **完整 Lua 5.1,可寫複雜 bot** |
| 物件系統 | 觸發器/別名/變數/巨集 | Triggers/Aliases/Scripts/Timers/Keys/Variables/Buttons |

zMUD-NG 取兩者長處、補兩者短處:

- 取 zMUD 的 **圖形化編輯器外觀**(工具列、左側分類圖示、簡潔表格佈局)
- 取 Mudlet 的 **物件分類體系**(8+ 物件類型,完整 API)
- 取 Mudlet 的 **Lua 引擎與 API 生態**(讓 Eira v27 等既有 bot 能跑)
- 自做 **效能基礎建設**(Tauri + Rust + xterm.js,對標 WinTin++)
- 自做 **中文支援**(BIG5/UTF-8 自動偵測、IME 自繪候選窗)

### 1.3 目標使用者

- **主要**:從 zMUD 時代延續至今、目前在 Mudlet 寫 Lua bot 的中文 MUD 老玩家(如阿貝)
- **次要**:習慣 zMUD/CMUD 操作邏輯但需要跨平台的玩家
- **次要**:Mudlet 用戶想要更好的中文支援與更輕量的客戶端
- **不在範圍**:從未接觸過 zMUD/Mudlet 的新手

### 1.4 核心設計原則

1. **效能優先**:任何 UI 設計取捨,效能輸了就否決
2. **致敬不抄襲**:UI 視覺與 zMUD 神似,但不嘗試讀取私有檔案格式
3. **Mudlet API 相容優先於語法相容**:既有 Lua bot 的搬移阻力降到最低
4. **三類物件統一範式**:Trigger / Alias / Timer 都是 Command 欄位 + Lua 編輯器雙模式
5. **跨平台**:Windows / macOS / Linux 一份程式碼,Windows 為主

### 1.5 範圍與非目標

**做**

- zMUD UI 風格 + Mudlet 物件分類體系
- 8 大物件類型:Triggers / Aliases / Scripts / Timers / Keys / Variables / Buttons / Errors
- Mudlet API 相容層(A 類完全相容、B 類等價實作、C 類明確不做)
- 原生 BIG5/UTF-8/GB2312 支援(自動偵測 + 手動切換)
- 跨平台(Windows / macOS / Linux)
- 自繪中文 IME 候選窗(繞過 Tauri WebView 的 IME bug)
- zMUD 路徑系統(`.spider` 短路徑)

**不做**

- 不讀取 zMUD 私有二進位 `.MUD` / `.zzz` 設定檔
- 不實作 MSP 音效協議
- 不實作 MXP 協議
- 不做付費註冊機制(專案開源 MIT)
- 不做 Web 版
- 不相容 Mudlet `generic_mapper` 套件(用我們自己的簡化地圖系統取代)
- 不相容 Mudlet `Geyser` UI 框架(用我們自己的視窗系統取代)
- 不實作 Mudlet `db` 模組(可用 SQLite/JSON 自行替代)
- 不實作 ATCP/GMCP 進階功能(中文 MUD 用不到)

---

## 2. 效能目標 (硬性指標)

| 指標 | 目標值 | 量測方式 |
|------|--------|----------|
| 文字接收吞吐 | ≥ 500 行/秒不掉幀 | 戰鬥洗螢幕模擬器 |
| 觸發器比對延遲 | ≤ 1ms / 100 條觸發器 / 行 | benchmark |
| Lua callback 延遲 | ≤ 100µs / 次 | benchmark |
| 應用啟動時間 | ≤ 1.5 秒(冷啟動) | 計時器 |
| 記憶體佔用 | ≤ 200MB(連線中,1000 行緩衝) | 工作管理員 |
| 安裝包大小 | ≤ 25MB(Windows) | 打包輸出 |
| 輸入到顯示延遲 | ≤ 16ms (60fps) | 螢幕錄影分析 |

---

## 3. 技術架構

### 3.1 技術棧

```
Tauri 2.0 + Rust 後端 + xterm.js 前端
├─ Rust 端
│  ├─ tokio              非同步、Telnet 連線
│  ├─ encoding_rs        BIG5/GB/UTF-8 (Mozilla,SIMD 加速)
│  ├─ regex              正則 (C 等級速度)
│  ├─ rusqlite           SQLite
│  ├─ mlua               Lua 5.1 引擎
│  ├─ rmpv               msgpack
│  └─ tracing            日誌
├─ 前端
│  ├─ xterm.js + WebGL addon    終端渲染
│  ├─ React 18                  設定面板與編輯器
│  ├─ Zustand                   狀態管理
│  ├─ Monaco Editor             Lua 程式碼編輯器(同 VS Code)
│  ├─ Tailwind CSS              樣式
│  └─ Radix UI                  無頭元件
└─ 腳本引擎
   ├─ zMUD 腳本 lexer/parser
   ├─ # 命令直譯器
   └─ Lua API 橋接(Mudlet API 相容)
```

### 3.2 關鍵架構決策

**決策 1:文字串流不經過 React**

`MUD 伺服器 → Telnet (Rust) → 編碼轉換 → 觸發器比對 → IPC (msgpack) → xterm.js`,React 完全不參與這條熱路徑,只渲染設定/編輯器面板。

**決策 2:觸發器 + Lua 都在 Rust 端**

觸發器表編譯成 `regex::RegexSet` 一次比對所有 pattern。命中後若觸發器有 Lua 動作,直接在 Rust 端 mlua 內呼叫,不跨 IPC 邊界,效能最佳。

**決策 3:自繪 IME 候選窗**

Tauri 2 的 WebView 在 Windows IME inline 編輯有已知問題。zMUD-NG 不依賴系統 IME 的 inline 模式,改用 W3C `CompositionEvent`,自繪命令列下方的候選窗。

**決策 4:設定檔用 SQLite + JSON**

```
~/.config/zmud-ng/
├─ profiles.db          SQLite (角色、伺服器、設定)
├─ profiles/
│  └─ <profile_id>/
│     ├─ triggers.json
│     ├─ aliases.json
│     ├─ timers.json
│     ├─ scripts.lua
│     ├─ variables.json
│     ├─ keys.json
│     └─ paths.json
├─ logs/
└─ themes/
```

**決策 5:Lua 編輯器用 Monaco**

Monaco 是 VS Code 的編輯器核心,內建 Lua syntax highlight、自動完成、錯誤提示,工程零成本掛載,顯著提升 bot 撰寫體驗。

### 3.3 IPC 設計

| 方向 | 事件 | 內容 |
|------|------|------|
| Rust → JS | `mud:output` | 已處理文字段(含 ANSI、字型提示) |
| Rust → JS | `mud:miniconsole` | 寫入子視窗的內容 |
| Rust → JS | `mud:status` | 連線狀態 |
| Rust → JS | `mud:lua_error` | Lua 執行錯誤 |
| JS → Rust | `mud:input` | 使用者輸入 |
| JS → Rust | `mud:command` | 內部命令 |
| JS → Rust | `mud:reload_scripts` | 腳本變更通知 |

---

## 4. 功能規格

### 4.1 連線管理

- Telnet 完整實作:IAC、GA、EOR、NAWS、NEW-ENVIRON、TTYPE、CHARSET
- 編碼自動偵測 + 手動切換
- 連線狀態列(時間、延遲、收/送字元數)
- 自動重連(可選)
- 連線記錄

### 4.2 主視窗 (xterm.js)

- ANSI 16/256/24-bit 色彩
- zMUD 簡寫色碼 (`&+R`、`&-B`、`&n` 等)
- CJK 寬字元正確渲染
- 文字選取 + 滑鼠右鍵複製
- 滾輪歷史(預設 10000 行)
- Ctrl+F 搜尋
- 字型(預設細明體 12pt)
- 行間距、字元間距可調

### 4.3 命令列

- 命令歷史(上下鍵)
- Tab 自動完成
- 多行貼上保護
- **自繪中文 IME 候選窗**
- 命令分隔符 `;`(可改)

### 4.4 物件編輯器 - 通用設計

zMUD-NG 採 **Mudlet 10 大物件分類體系** 為主結構,但**外觀採 zMUD 工具列風格**。

**左側分類欄(8 個必做 + 2 個加分):**

| 圖示 | 分類 | 對應 zMUD | 階段 |
|------|------|-----------|------|
| 觸發 | Triggers | 觸發 | Phase 2 |
| 別名 | Aliases | 別名 | Phase 2 |
| 腳本 | Scripts | (zMUD 無) | Phase 3 |
| 計時 | Timers | (zMUD 無獨立分類,綁觸發器) | Phase 2 |
| 巨集 | Keys | 巨集 | Phase 2 |
| 變數 | Variables | 變數 | Phase 2 |
| 路徑 | Paths | 路徑 | Phase 4 |
| 錯誤 | Errors | (zMUD 無) | Phase 3 |
| 按鈕 | Buttons | (zMUD 工具列) | 加分 |
| 統計 | Statistics | (zMUD 無) | 加分 |

**頂部工具列(zMUD 風快速捷徑):**

```
[啟用] [儲存] [新增] [新增群組] [刪除] [匯入] [匯出] [模組] [儲存設定檔]
```

**主編輯區布局**:依物件類型不同,但採用**統一範式**(見 4.5)。

### 4.5 三類物件統一範式:Command + Lua 雙模式

Trigger / Alias / Timer 三類物件的編輯器**結構一致**,降低使用者學習成本:

```
┌──────────────────────────────────────────────────────────┐
│ Name: [_______________]  Command: [____________(可選)__] │
├──────────────────────────────────────────────────────────┤
│ Pattern / Time / Key 區(因物件類型不同)                 │
│ [pattern 1] [type ▼]                                     │
│ [pattern 2] [type ▼]                                     │
│ [pattern 3] [type ▼]                                     │
├──────────────────────────────────────────────────────────┤
│ 屬性:[fire length] [優先級] [群組] [highlight] ...      │
├──────────────────────────────────────────────────────────┤
│ Lua 程式碼 (Monaco 編輯器,可選):                       │
│ ┌────────────────────────────────────────────────────┐  │
│ │ -- 在這裡寫 Lua                                    │  │
│ │                                                    │  │
│ └────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────┘
```

**執行語意**:
1. 物件命中時,先送出 `Command` 欄位的字串(若有)
2. 然後執行 Lua 程式碼(若有)
3. 兩者都可省略,但至少要有其一

**簡單觸發器**:只填 Command 一行,跟 zMUD 一樣方便。
**複雜觸發器**:寫 Lua,獲得完整 Mudlet 級能力。
**中等複雜度**:命令字串 + 一段 Lua 處理後續邏輯,兩者協作。

### 4.6 觸發器 (Trigger)

**Pattern 區**:多行 pattern,每行可獨立選類型:

| Type | 說明 |
|------|------|
| substring | 字串包含(預設) |
| regex | 正則(Rust regex 語法) |
| exact match | 整行精確相符 |
| begin of line substring | 行首字串 |
| colour trigger | 色彩觸發 |
| line spacer | 多行觸發的行佔位 |
| Lua function | 用 Lua 函式判斷 |
| Prompt | 提示符觸發 |

**Multi-pattern 處理模式**:
- `OR / Multi-item`:任一命中即觸發(預設)
- `AND`:全部命中才觸發
- `序列`:必須依順序連續命中(用 line spacer 補空白行)

**屬性**:
- `fire length (extra lines)`:多行觸發要抓額外幾行
- `only pass matches`:Lua 中 `line` 只給命中的行
- `match all`:全部 pattern 都命中才視為命中
- `highlight` + 前景/背景色:命中文字螢光標示
- `play sound`:**不做**(對應 MSP 音效)
- `priority`:優先級(數字大者先執行)
- `group`:所屬群組(影響整批 enable/disable)

### 4.7 別名 (Alias)

- 結構同觸發器,但 pattern 是命令列輸入比對
- 支援字串前綴、正則
- 參數 `%1` ~ `%99`、`%*` (zMUD 風格)
- Lua 內可用 `matches[1]`、`matches[2]` 等(Mudlet 風格)
- 兩種風格並存

### 4.8 計時器 (Timer)

**Time 欄位**:`hours : minutes : seconds . milliseconds`(完全照 Mudlet 排版)

**結構**:Name + Command + Time + Lua

**模式**:
- 預設啟用(checkbox 在列表勾選)
- 可被 Lua 用 `enableTimer(name)` / `disableTimer(name)` 控制
- 預設 repeat;設成只執行一次需在 Lua 中 `disableTimer(self)` 收尾

**對應測試金標準**:`look` timer = `Time: 00:01:00.000` + `Command: look` + `Lua: 空`,zMUD-NG 必須能 1:1 重現。

### 4.9 腳本 (Script)

**結構**:Name + Registered Events + Lua

- 載入 profile 時執行一次(等同 Mudlet 行為)
- 可註冊事件(內建事件 + 使用者自定事件)
- 沒有 Pattern 區
- 用於定義函式庫(如 Eira v27)

### 4.10 巨集 (Keys)

- KeyCode 偵測(支援 Ctrl / Alt / Shift 修飾)
- 結構:KeyCombo + Command + Lua
- 預設綁定 zMUD 經典 numpad 布局(8/2/4/6 = N/S/W/E,7/9/1/3 = NW/NE/SW/SE,5 = look)

### 4.11 變數 (Variables)

- `@var` 引用語法(zMUD 風)
- Lua 中以 `vars.varname` 讀寫(自製對映,讓兩種風格並存)
- 全域 / Profile / 暫存 三層
- 支援字串、數字、布林、列表、表
- GUI 編輯器:列表 + 編輯區

### 4.12 路徑系統 (Paths) - Phase 4

- zMUD 招牌功能,以 `.spider` / `.thalos` 等短名稱代表方向序列
- 語法:`.<count><direction>` 串接,如 `.2s13ws2wnwu`
- GUI 編輯器:路徑名稱 + 方向序列 + 速度設定
- Lua API:`runPath("spider")` 啟動

### 4.13 子視窗系統 (MiniConsole / UserWindow)

**這是測試金標準「自動建立擷取視窗」+「Tell擷取」的核心需求。**

**兩種子視窗:**

1. **MiniConsole** - 嵌入主視窗的子區域(類似 Mudlet `createMiniConsole`)
   - 固定位置,不可拖
   - 用於狀態列、HP/MP 條等
2. **UserWindow** - 浮動子視窗(類似 Mudlet `openUserWindow`)
   - 可拖、可調整大小、可獨立關閉
   - 用於訊息分流(Tell訊息、國家頻道、訓練廳紀錄)

**API**:

```lua
-- 建立
openUserWindow(name)            -- 開新浮動視窗
createMiniConsole(name, x, y, w, h)  -- 開內嵌子區

-- 寫入
cecho(name, "<gray>text</gray>")
echo(name, "plain text")
appendBuffer(name)              -- 把上次 copy() 的內容附加進去

-- 控制
clearUserWindow(name)
hideUserWindow(name) / showUserWindow(name)
closeUserWindow(name)

-- 屬性
setBackgroundColor(name, r, g, b)
setUserWindowTitle(name, title)
```

**GUI**:
- 視窗布局可儲存(每個 profile 獨立)
- 連線時自動套用儲存的布局

### 4.14 主緩衝區操作 API

**這是測試金標準「Tell擷取」的核心需求。**

```lua
-- 選取
selectCurrentLine()             -- 選取當前處理中的行
selectString(text, occurrence)  -- 選取主緩衝區中第 N 次出現的字串
selectSection(start, length)    -- 選取指定範圍
deselect()

-- 操作
copy()                          -- 複製選取到內部緩衝
cut()
paste()
appendBuffer(window_name)       -- 把複製的內容貼到指定視窗
prependBuffer(window_name)
replace(text)                   -- 取代選取
deleteLine()                    -- 刪除當前行
getCurrentLine()                -- 取得當前處理中的行(純文字)
```

**實作關鍵**:這套 API 跟 trigger 系統共享狀態 — 「current line」是觸發器當前正在處理的那行。實作時要小心狀態管理。

### 4.15 內建事件系統

**這是測試金標準「自動建立擷取視窗」的核心需求。**

**內建事件**(Phase 3 必做):

| 事件名稱 | 觸發時機 |
|----------|----------|
| `sysConnectionEvent` | 連線成功 |
| `sysDisconnectionEvent` | 斷線 |
| `sysWindowResizeEvent` | 主視窗大小變化 |
| `sysExitEvent` | 程式關閉前 |
| `sysProfileLoaded` | profile 載入完成 |
| `sysLoadEvent` | 全部腳本載入完畢 |

**API**:

```lua
registerAnonymousEventHandler(event_name, function() ... end)
raiseEvent(event_name, ...)     -- 自定事件
unregisterAnonymousEventHandler(handle)
```

**Phase 3+ 加分事件**:`sysProtocolEnabled`、`sysTelnetEvent` 等(用到再加)。

### 4.16 物件群組與分類

- 每類物件可分組(對應 Mudlet 的 group folder)
- 群組可整批 enable/disable
- Lua API:`enableGroup(name)` / `disableGroup(name)`
- GUI:左側樹狀展開,可拖拉分組

### 4.17 設定面板

- 字型、色彩、行間距
- 命令列行為
- 連線設定
- IME 設定
- 進階(除錯日誌、效能監控)

### 4.18 加分功能 (Phase 4+)

- 簡化視覺地圖系統(取代 generic_mapper)
- 路徑系統 (`.spider`)
- 狀態列(從變數綁定 HP/MP 條)
- 計時器面板(顯示啟用中的所有 timer)
- Buttons 物件(自訂按鈕)
- Mudlet `.mpackage` 套件匯入
- 主題系統

---

## 5. Mudlet API 相容層

zMUD-NG 提供 Mudlet API 子集相容層,以「測試金標準四件組」為驗證基準。

### 5.1 A 類:完全相容(Phase 3 W3 必做)

腳本邏輯完全等價,行為與 Mudlet 一致。

| API | 用途 | 測試金標準引用 |
|-----|------|-------------|
| `send(cmd)` | 送命令給遊戲 | Eira v27 |
| `tempTimer(delay, fn)` | 一次性計時器 | Eira v27 |
| `killTimer(id)` | 終止計時器 | Eira v27 |
| `tempTrigger(pattern, fn)` | 動態建立 substring trigger | Eira v27 |
| `tempRegexTrigger(pattern, fn)` | 動態建立 regex trigger | Eira v27 |
| `killTrigger(id)` | 終止觸發器 | Eira v27 |
| `enableTimer(name)` | 啟用具名計時器 | Eira v27 |
| `disableTimer(name)` | 停用具名計時器 | Eira v27 |
| `enableTrigger(name)` / `disableTrigger(name)` | 啟用/停用具名觸發器 | - |
| `enableAlias(name)` / `disableAlias(name)` | 啟用/停用具名別名 | - |
| `cecho(text)` | 寫入主視窗(色彩標籤) | Eira v27 |
| `echo(text)` | 寫入主視窗(純文字) | - |
| `matches[N]` | 正則捕獲群(1-based) | Eira v27 |
| `multimatches[][]` | 多行觸發器捕獲 | - |
| `line` | 當前處理的行 | Eira v27 |
| `tonumber / tostring / type` | Lua 標準 | Eira v27 |
| `pcall / xpcall / error` | Lua 標準 | Eira v27 |
| `table.*` / `string.*` / `math.*` / `os.*` | Lua 標準庫 | Eira v27, Tell擷取 |

### 5.2 B 類:等價實作(Phase 3 W4 必做)

語意相容,但底層實作可能不同(例如基於我們自己的視窗系統)。

| API | 用途 | 測試金標準引用 |
|-----|------|-------------|
| `openUserWindow(name)` | 開浮動子視窗 | 自動建立擷取視窗 |
| `createMiniConsole(name, x, y, w, h)` | 開內嵌子區 | - |
| `cecho(window_name, text)` | 雙參數版,寫入子視窗 | Tell擷取 |
| `echo(window_name, text)` | 同上,純文字 | - |
| `selectCurrentLine()` | 選取當前處理行 | Tell擷取 |
| `selectString(text, n)` | 選取字串第 n 次出現 | - |
| `copy()` | 複製選取 | Tell擷取 |
| `appendBuffer(window_name)` | 附加複製內容到子視窗 | Tell擷取 |
| `replace(text)` | 取代選取 | - |
| `deleteLine()` | 刪除當前行 | - |
| `getCurrentLine()` | 取得當前行純文字 | - |
| `registerAnonymousEventHandler(event, fn)` | 註冊事件 | 自動建立擷取視窗 |
| `raiseEvent(event, ...)` | 觸發自定事件 | - |
| `setBackgroundColor / setFgColor` | 子視窗色彩 | - |
| `expandAlias(text)` | 展開別名(遞迴上限 10) | - |
| `feedTriggers(text)` | 把字串送給觸發器引擎處理 | - |
| `getMudletHomeDir()` | 取得 profile 目錄 | - |

### 5.3 C 類:不做(明確不支援)

呼叫這些 API 會在 Errors 視窗印警告,並回傳 nil 或 noop。

| API 群組 | 不做的原因 |
|----------|-----------|
| `Geyser.*` | UI 框架,我們用自己的視窗系統 |
| `db.*` | 資料庫模組,可用 Lua 直接呼叫 SQLite 替代 |
| `getRoomCoordinates` 等地圖 API | 我們做自己的簡化地圖 |
| `generic_mapper` 套件相依 API | 不相容 |
| `tts.*`(語音合成) | 範圍外 |
| ATCP / GMCP 進階 | 中文 MUD 用不到 |
| `playSoundFile` / `loadSoundFile` | MSP 不做 |
| Discord rich presence | 範圍外 |

### 5.4 相容性測試套件

Phase 3 結束時必須通過以下測試:

```
test_eira_v27_can_run        - Eira v27 載入無錯誤
test_eira_v27_castall_phase  - 模擬 castall 流程,phase 0→1 正確切換
test_eira_v27_combat_loop    - 模擬戰鬥訊息,phase 2~9 正確推進
test_auto_create_window      - sysConnectionEvent 觸發,3 個 UserWindow 建立
test_tell_capture_basic      - 收到「告訴你」訊息,Tell訊息 視窗有內容
test_tell_capture_timestamp  - 時間戳格式 [HH:MM:SS] 正確
test_look_timer_repeats      - look timer 啟用後,每 60 秒 send 一次 look
test_look_timer_disable      - disableTimer("look") 後不再 send
```

---

## 6. zMUD 腳本語法相容性

### 6.1 必須支援(Phase 2)

| 語法 | 說明 | 範例 |
|------|------|------|
| `%1` ~ `%99` | 參數 | `kill %1` |
| `%*` | 所有參數 | `say %*` |
| `@var` | 變數引用 | `hp @hp` |
| `&+R` ~ `&+W` | 前景色簡寫 | `&+Rred&n` |
| `&-R` ~ `&-W` | 背景色 | |
| `&n` | 重置 | |
| `;` | 命令分隔 | `kill orc;flee` |
| `{}` | 區塊 | `#if @hp<50 {flee}` |
| `~` | 跳脫 | `~%1` |
| `#命令 參數` | 內建命令 | `#wait 1000` |

### 6.2 # 命令清單(Phase 2)

```
#alias #unalias        別名管理
#trigger #untrigger    觸發器管理
#var #unvar            變數管理
#math                  數學運算
#if                    條件
#while #loop           迴圈
#wait                  延遲
#alarm                 定時
#send #say             送出/顯示
#window                子視窗管理(對應 openUserWindow)
#tab                   tab 切換
#log                   日誌
#beep                  提示音
#echo                  本地顯示
#color                 色彩
#help                  說明
#read                  執行腳本檔
#class                 群組管理
#t+ #t-                觸發器群組啟停
#capture               擷取
#exec                  執行外部命令(沙箱)
#lua                   執行 Lua 片段(整合點)
```

### 6.3 zMUD ↔ Lua 互通

`#lua` 命令是兩個世界的橋樑:

```
#alias eira {#lua startEiraBot()}
#alias eirastop {#lua stopEiraBot()}
```

意味著你可以用 zMUD 風格的 `#alias` 定義,動作裡呼叫 Mudlet 風格的 Lua 函式。

---

## 7. 資料模型

### 7.1 SQLite Schema (`profiles.db`)

```sql
CREATE TABLE profiles (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    mud_name TEXT NOT NULL,
    host TEXT NOT NULL,
    port INTEGER NOT NULL,
    encoding TEXT NOT NULL DEFAULT 'big5',
    auto_login INTEGER DEFAULT 0,
    username_enc BLOB,
    password_enc BLOB,
    auto_commands TEXT,
    font_family TEXT DEFAULT '細明體',
    font_size INTEGER DEFAULT 12,
    theme_id INTEGER,
    layout_json TEXT,                       -- 視窗布局
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    last_used_at DATETIME
);

CREATE TABLE themes (...);
CREATE TABLE connection_history (...);
```

### 7.2 物件儲存(每 profile 一個目錄)

```
profiles/<profile_id>/
├─ triggers.json    觸發器(含群組樹狀結構)
├─ aliases.json
├─ timers.json
├─ keys.json
├─ variables.json
├─ paths.json
├─ scripts.lua      所有 Script 物件,以特殊註解分隔
└─ buttons.json     (加分)
```

### 7.3 Trigger JSON Schema(範例)

```json
{
  "version": 1,
  "groups": [
    {
      "name": "default",
      "enabled": true,
      "triggers": [
        {
          "id": "trg_001",
          "name": "Tell擷取",
          "command": "",
          "patterns": [
            {"type": "substring", "text": "告訴你"},
            {"type": "substring", "text": "你告訴"},
            {"type": "substring", "text": "回答你"},
            {"type": "substring", "text": "你回答"},
            {"type": "substring", "text": "說道"}
          ],
          "multi_mode": "or",
          "fire_length": 0,
          "highlight": null,
          "lua_code": "cecho(\"Tell訊息\", \"\\n<gray>\" .. os.date(\"[%H:%M:%S]\") .. \" \")\nselectCurrentLine()\ncopy()\nappendBuffer(\"Tell訊息\")",
          "enabled": true,
          "priority": 0
        }
      ]
    }
  ]
}
```

---

## 8. 專案結構

```
zmud-ng/
├─ src-tauri/                  Rust 主進程
│  ├─ src/
│  │  ├─ main.rs
│  │  ├─ telnet/
│  │  ├─ scripting/
│  │  │  ├─ zmud/               # 命令直譯器
│  │  │  └─ lua/                Lua API 橋接
│  │  │     ├─ mod.rs
│  │  │     ├─ api_a_core.rs    A 類 API
│  │  │     ├─ api_b_window.rs  B 類:子視窗
│  │  │     ├─ api_b_buffer.rs  B 類:緩衝區
│  │  │     └─ api_b_event.rs   B 類:事件
│  │  ├─ trigger/
│  │  ├─ db/
│  │  └─ ipc.rs
│  ├─ Cargo.toml
│  └─ tauri.conf.json
├─ src/                        前端 (TypeScript)
│  ├─ App.tsx
│  ├─ components/
│  │  ├─ Terminal.tsx
│  │  ├─ CommandLine.tsx
│  │  ├─ ImeComposer.tsx
│  │  ├─ MacroPad.tsx
│  │  ├─ editors/
│  │  │  ├─ TriggerEditor.tsx
│  │  │  ├─ AliasEditor.tsx
│  │  │  ├─ TimerEditor.tsx
│  │  │  ├─ ScriptEditor.tsx       Monaco
│  │  │  ├─ KeysEditor.tsx
│  │  │  └─ VariablesEditor.tsx
│  │  ├─ ProfileManager.tsx
│  │  └─ Settings.tsx
│  ├─ stores/
│  └─ ipc/
├─ tests/
│  ├─ rust/
│  ├─ compat/                  Mudlet 相容性測試套件
│  │  ├─ eira_v27_test.rs
│  │  ├─ tell_capture_test.rs
│  │  └─ look_timer_test.rs
│  └─ e2e/                     Playwright
├─ docs/
│  ├─ PRD.md
│  ├─ scripting-reference.md
│  ├─ mudlet-api-compat.md
│  └─ architecture.md
├─ package.json
├─ README.md
└─ LICENSE                     MIT
```

---

## 9. 里程碑與驗收標準

### Phase 1 (W1~W2):核心連線 + 中文顯示

**目標**:用 KK 玩遊戲,文字不亂碼,但功能陽春。

任務:
- Tauri 2 專案搭建、CI/CD
- Telnet 完整實作
- BIG5/UTF-8 編碼轉換
- xterm.js 整合 + WebGL renderer
- 命令列 + 自繪 IME 候選窗
- ANSI + zMUD 簡寫色碼
- 基本連線設定

**驗收**:
- 用 eira 登入 KK,中文不亂碼
- 注音、倉頡輸入正常
- 戰鬥畫面捲動 ≥ 500 行/秒不掉幀
- 啟動時間 ≤ 1.5 秒

### Phase 2 (W3):zMUD 核心 + 物件編輯器骨架

**目標**:能用 zMUD 風格寫簡單觸發器,圖形編輯器可用。

任務:
- 觸發器引擎(`RegexSet` 一次比對)
- 別名引擎
- 計時器引擎(GUI 具名 + Lua tempTimer)
- 變數系統(`@var` + Lua `vars.*`)
- 巨集鍵盤(numpad 預設綁定)
- 30 個核心 `#` 命令
- 物件編輯器 GUI(Triggers/Aliases/Timers/Keys/Variables 五大分類)
- Command + Lua 雙模式範式

**驗收**:
- `#alias kk {kill %1}` 正確展開
- `#trigger {你被狼咬了一口} {flee}` 正確觸發
- 觸發器比對基準 ≤ 1ms / 100 條 / 行
- 計時器準確度 ±50ms
- 圖形編輯器三類物件 CRUD 都通

### Phase 3 (W4~W5):Lua + Mudlet API 相容層

**目標**:測試金標準四件組能跑。

**W4 任務(A 類 API)**:
- mlua 整合到 Rust 側
- A 類 API(send/tempTimer/tempTrigger/cecho/matches/line 等 18 個)
- Script 物件編輯器(Monaco)
- Errors 視窗
- `#lua` 命令橋接

**W4 驗收**:
- **Eira v27 載入無錯誤,castall 流程能跑通**

**W5 任務(B 類 API)**:
- MiniConsole / UserWindow 系統
- 主緩衝區操作 API(select/copy/replace 等)
- 內建事件系統(sysConnectionEvent 等 6 個)
- B 類 API(openUserWindow / appendBuffer / selectCurrentLine 等 17 個)
- 視窗布局儲存

**W5 驗收(測試金標準四件組)**:
- ✓ Eira v27 完整跑一輪
- ✓ 自動建立擷取視窗 — 連線時 3 個 UserWindow 自動建立
- ✓ Tell擷取 — 私聊訊息正確進入 Tell訊息 視窗、時間戳格式正確
- ✓ look timer — `enableTimer("look")` 後每 60 秒 send 一次

### Phase 4 (W6):多視窗 + 角色資料庫

**目標**:多開、切角色、視窗布局。

任務:
- 角色資料庫(SQLite + 加密)
- 多 tab(同時連 eira / qunqun / minjeong)
- 視窗水平/垂直分割(主視窗的)
- 設定匯入匯出

**驗收**:
- 三個角色同時連線無互相干擾
- 視窗布局儲存後重啟仍正確

### Phase 5 (W7):路徑 + 加分

任務:
- 路徑系統(`.spider`)
- Buttons 物件
- 簡化地圖系統(取代 generic_mapper)
- 狀態列(變數綁定)
- Mudlet `.mpackage` 匯入工具

**驗收**:依實際取捨。

---

## 10. 測試計畫

### 10.1 Rust 單元測試

- Telnet 各種 IAC 序列
- 編碼轉換邊界(BIG5 不完整序列、混合編碼)
- 觸發器引擎(正則、群組、優先級)
- 計時器精準度
- # 命令直譯器
- Lua API 橋接

### 10.2 Mudlet 相容性測試套件(關鍵)

每一個測試金標準項目都有對應的整合測試,**Phase 3 結束必須全綠**。

```rust
#[test]
fn test_eira_v27_castall_flow() {
    let mut session = MockSession::new();
    session.load_script("tests/fixtures/eira_v27.lua");
    session.exec("startEiraBot()");
    
    // 模擬「目前法力已補滿」訊息
    session.feed_line("目前法力已補滿。");
    
    // 應該送出「tell one castall」
    assert_eq!(session.last_sent(), "tell one castall");
    assert_eq!(session.lua_var("eiraCastRequested"), Value::Boolean(true));
}

#[test]
fn test_tell_capture_creates_window_content() {
    let mut session = MockSession::new();
    session.load_script("tests/fixtures/auto_create_windows.lua");
    session.load_trigger("tests/fixtures/tell_capture.json");
    session.connect();  // 觸發 sysConnectionEvent
    
    assert!(session.has_user_window("Tell訊息"));
    
    session.feed_line("某某告訴你: 哈囉");
    
    let buf = session.user_window_buffer("Tell訊息");
    assert!(buf.contains("某某告訴你"));
    assert!(buf.contains_regex(r"\[\d{2}:\d{2}:\d{2}\]"));
}
```

### 10.3 效能測試 (Criterion.rs)

- 文字吞吐
- 觸發器比對延遲
- Lua callback 延遲
- 啟動時間

### 10.4 端對端測試 (Playwright)

- UI 互動
- IME 輸入
- 跨 profile 切換

### 10.5 真實環境驗證

- KK 萬王之王連續使用 1 週
- Eira / Qunqun / Minjeong 三角色 bot 實際運作

---

## 11. 風險與緩解

| 風險 | 衝擊 | 緩解 |
|------|------|------|
| Tauri 2 IME bug | 高 | 自繪候選窗,完全繞過 WebView IME |
| xterm.js WebGL 在某些 GPU 不穩 | 中 | 提供 Canvas renderer 備援 |
| 效能達不到 | 中 | 先 benchmark 再做 UI |
| Mudlet B 類 API 實作量比預期大 | 中 | Phase 3 排 2 週,留緩衝 |
| 跨平台打包問題(macOS notarization) | 低 | Phase 1 先 Windows |
| KK 伺服器特殊行為 | 中 | 先 packet capture 分析 |
| 既有 bot 用了 C 類 API | 中 | 已盤點 Eira v27 + Tell擷取 + 自動建立視窗,均無 C 類依賴 |
| Mudlet undocumented behavior | 低 | 測試金標準作為驗收基準,實作差異即 bug |
| Lua 跨語言邊界 overhead | 低 | mlua 實測 ≤ 100µs/次,中文 MUD 流量無影響 |

---

## 12. 開發環境

| 項目 | 版本/工具 |
|------|-----------|
| Rust | 1.80+ |
| Node.js | 20 LTS |
| Tauri | 2.0 |
| Lua | 5.1 (mlua) |
| 包管理 | pnpm |
| 編輯器 | VS Code + rust-analyzer |
| 主開發平台 | Windows 11 |
| CI/CD | GitHub Actions(三平台 build) |
| 發布 | GitHub Releases |
| 授權 | MIT |

---

## 13. 對外承諾

- 完全開源(MIT),GitHub `qqoqto/zmud-ng`
- 永久免費,無註冊機制
- 不收集使用者資料,所有資料本機儲存
- 不主動連線除使用者指定的 MUD 以外的伺服器

---

## 附錄 A:詞彙表

- **MUD**:Multi-User Dungeon
- **MSP / MXP**:MUD 音效 / 延伸協議
- **IAC**:Telnet 命令前綴 (0xFF)
- **CJK**:中日韓寬字元
- **IME**:輸入法編輯器
- **xterm.js**:Web 終端機模擬器
- **MiniConsole**:嵌入主視窗的子區域
- **UserWindow**:浮動子視窗
- **Geyser**:Mudlet 的 UI 框架(我們不做)
- **mpackage**:Mudlet 套件格式
- **mlua**:Rust 的 Lua 5.1 嵌入函式庫

---

## 附錄 B:參考資料

- zMUD 4.62 readme.txt
- Mudlet 官方 API 文件 `https://wiki.mudlet.org/w/Manual:Lua_Functions`
- TinTin++ 文件 `https://tintin.mudhalla.net/`
- Tauri 2 官方文件 `https://v2.tauri.app/`
- xterm.js 官方文件 `https://xtermjs.org/`
- mlua crate `https://crates.io/crates/mlua`
- RFC 854(Telnet)、RFC 1572(NEW-ENVIRON)

---

## 附錄 C:Mudlet Trigger Type 對照表

| Mudlet Type | zMUD-NG 實作 |
|-------------|--------------|
| `substring` | Rust `string::contains` |
| `regex` | Rust `regex` crate |
| `exact match` | `==` |
| `begin of line substring` | `string::starts_with` |
| `colour trigger` | 解析 ANSI 序列後比對前/背景色組合 |
| `line spacer` | 空白佔位,僅用於多行序列觸發 |
| `Lua function` | 把 line 餵給 Lua 函式,取回布林 |
| `Prompt` | 偵測 telnet GA 前的最後一行 |

---

## 附錄 D:測試金標準四件組

以下四份程式碼是 Phase 3 結束的硬驗收基準。zMUD-NG 必須在「**腳本內容零修改**」的前提下,讓這四份在 zMUD-NG 上跑出與 Mudlet 上完全相同的行為。

**D.1 Eira 自動 castall + 打怪腳本 v27**(已完整收錄,見 `tests/fixtures/eira_v27.lua`)

**D.2 自動建立擷取視窗**

```lua
registerAnonymousEventHandler("sysConnectionEvent", function()
    openUserWindow("國家頻道")
    openUserWindow("Tell訊息")
    openUserWindow("訓練廳紀錄")
end)
```

**D.3 Tell擷取 觸發器**

- Patterns(substring,5 個):`告訴你` / `你告訴` / `回答你` / `你回答` / `說道`
- Multi-mode:OR / Multi-item
- Lua:
```lua
cecho("Tell訊息", "\n<gray>" .. os.date("[%H:%M:%S]") .. " ")
selectCurrentLine()
copy()
appendBuffer("Tell訊息")
```

**D.4 look 計時器**

- Name: `look`
- Command: `look`
- Time: `00:01:00.000`(每 1 分鐘)
- Lua: 空
- 預設 disabled,由 Eira v27 控制

---

## 附錄 E:不相容 Mudlet 套件清單

以下 Mudlet 套件**不會**自動相容,需手動處理:

| 套件 | 狀態 | 替代方案 |
|------|------|----------|
| `generic_mapper` | 不相容 | Phase 5 自製簡化地圖系統 |
| `Geyser.*` UI | 不相容 | 用 zMUD-NG 自有視窗系統 |
| `db` 模組 | 不相容 | Lua 內直接呼叫 SQLite |
| `mpkg` 套件管理 | Phase 5 提供 `.mpackage` 匯入 | 手動匯入 |
| TTS 語音 | 不相容 | 範圍外 |
| Discord rich presence | 不相容 | 範圍外 |

---

*文件結束 — v1.1*
