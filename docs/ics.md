# ICS 格式

由 `renderCalendar()`（`service/cloudflare/src/calendar.ts`）輸出，路由 `GET /calendar/{token}.ics`。

## 檔案結構

```ics
BEGIN:VCALENDAR
VERSION:2.0
PRODID:-//TronClass Calendar//Personal Calendar//ZH
CALSCALE:GREGORIAN
X-WR-CALNAME:TronClass 個人行事曆
BEGIN:VEVENT
UID:c128027-activities-884252-deadline@tronclass-calendar
DTSTAMP:20261001T080000Z
LAST-MODIFIED:20261001T080000Z
SEQUENCE:0
DTSTART:20260916T145900Z
DTEND:20260916T155900Z
SUMMARY:[課程名稱] Week 1 Homework · 截止
DESCRIPTION:…
URL:https://eclass.yuntech.edu.tw/course/128027/learning-activity#/884252
TRANSP:TRANSPARENT
END:VEVENT
END:VCALENDAR
```

- 事件依 UID 排序，輸出穩定，可用 `ETag`（SHA-256）判斷是否變更；支援 `If-None-Match` → `304`。
- 時間一律 UTC（`...Z`），沒有 `VTIMEZONE`；網頁才轉為 Asia/Taipei。
- `TRANSP:TRANSPARENT`：不佔用忙碌時間。不設定 `VALARM`。
- `allDay` 在 `CalendarEvent` 保留，但目前所有事件為 `false`，輸出 `DTSTART:` 而非 `VALUE=DATE`。

## 文字規則（RFC 5545）

- 跳脫：`\` → `\\`、`;` → `\;`、`,` → `\,`、換行 → `\n`、移除 NUL。
- 折行：每行最多 75 bytes（UTF-8），續行以 `CRLF` + 空白開頭，不拆開字元。
- 行尾 `CRLF`，檔案以 `CRLF` 結束。
- 回應 `Content-Type: text/calendar; charset=utf-8`、`Cache-Control: private, no-cache`。

## 事件如何產生

每個活動可產生多個「時間標記」事件，**不是**鋪滿整個活動期間。

| 角色（role） | 來源欄位 | 標題後綴 | 顯示區間 |
| --- | --- | --- | --- |
| `start` | `start_time` | 開始 | 原始時刻 → +1 小時 |
| `deadline` | `deadline` | 截止 | 原始時刻 −1 小時 → 原始時刻 |
| `end` | `end_time`（僅在沒有 `deadline` 時） | 結束 | 同上 |
| `peer-start` / `peer-end` | `inter_score_map.start_time` / `end_time` | 互評開始／結束 | 同開始／截止 |
| `intra-start` / `intra-end` | `intra_score_map.start_time` / `end_time` | 組內評分開始／結束 | 同開始／截止 |

- 有 `deadline` 時忽略 `end_time`（作業中兩者相同；討論區沒有 `deadline`，才用 `end_time`）。
- 互評／組內評分的開始與結束相同時只留開始。
- `publish_time`、`announce_score_time` 只出現在說明，不建立事件。
- 活動沒有任何有效時間時，不產生事件，只留在網頁。

### 時間異常

| 情形 | 處理 |
| --- | --- |
| 格式無效（須為含時區的 ISO 8601） | 略過該時間，記錄「…時間無效：原值」警告 |
| 開始晚於截止／結束 | 不視為一段時間（`durationMs=0`），各自列為個別標記，記錄警告 |
| 完全沒有有效時間 | 不產生事件 |

警告寫入 `meta.warnings`，網頁狀態頁顯示，並附加在事件說明末尾。

## UID 與版本

```text
c{course_id}-{source}-{activity_id}-{role}@tronclass-calendar
```

例：`c128027-exam-list-57962-start@tronclass-calendar`

- 同一角色的時間改變不換 UID，行事曆 App 會視為更新而非新增。
- 比較內容時排除 `sequence`、`modified`。內容不變時 `SEQUENCE`、`LAST-MODIFIED` 保持不變；有變更才 `SEQUENCE+1` 並更新時間。
- `DTSTAMP` 與 `LAST-MODIFIED` 都用 `modified`。
- 新增角色（例如後來才出現截止時間）會是新的 UID。

## 欄位內容

| ICS 欄位 | 內容 |
| --- | --- |
| `SUMMARY` | `[課程名稱] 活動標題 · 開始／截止／…` |
| `DESCRIPTION` | 見下 |
| `URL` | 完整活動或測驗網址 |

`DESCRIPTION` 排版（同一活動的所有事件共用）：

```text
活動標題
課程：…
類型：作業 (homework)
來源：activities
活動 ID：884252
開始：2026-09-10T09:00:00Z
截止：…
結束：…
發布：—
成績公布：—
互評開始：— … 組內評分結束：—
（僅測驗）總題數、可作答次數、已繳交次數、作答限時（原始 limit_time，單位未確認）
活動說明：
（description 去除 HTML 的純文字）
活動網址：https://…
警告：…（有才顯示）
```

- 沒有值顯示 `—`；物件值以 JSON 字串輸出。
- 活動說明的 HTML 先移除 `script/style/iframe/object/template`，`<br>`、`</p>`、`</div>`、`</li>`、`</tr>`、`</h1–4>` 換成換行，其餘標籤移除，並還原基本實體（`&amp; &lt; &gt; &quot; &apos; &nbsp;` 與數字實體）。說明不當 HTML 渲染。
- 類型中文名：`exam` 測驗、`forum` 討論區、`homework` 作業、`material` 教材、`online_video` 影片、`page` 頁面、`questionnaire` 問卷、`web_link` 連結；其他類型顯示原值。

## 篩選

訂閱網址可帶 query，以逗號分隔或重複多次：

```text
/calendar/{token}.ics?courses=128027,128030&types=homework,exam
```

- `courses`：課程 ID；`types`：活動類型。
- 參數存在但為空，代表選取「無」，輸出空日曆。
- 尚無快照時回傳 `503` 與 `Retry-After: 300`。token 錯誤回傳 `404`。
