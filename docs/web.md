# 網頁資料

兩種網頁入口，資料來源不同：

| 入口 | 資料來源 | 儲存 |
| --- | --- | --- |
| Service 網頁（`service/cloudflare/public/`） | Worker 自己的 HTTP API（讀 SQLite 快照） | 伺服器端 |
| Bookmarklet（`bookmarklet/src/bookmarklet.js`） | 登入中的瀏覽器直接呼叫 TronClass API | 不儲存 |

## Service HTTP 介面

| 路由 | 認證 | 說明 |
| --- | --- | --- |
| `POST /api/login` | 同源 Origin | body `{ "key": "網頁密鑰" }`，限 4 KiB、`application/json`；設定 7 天簽章 Cookie `__Host-tronclass` |
| `POST /api/logout` | 同源 Origin | 清除 Cookie |
| `GET /api/status` | Cookie | 同步進度與來源狀態 |
| `GET /api/activities` | Cookie | 已發布課程、活動、事件；可帶 `courses`、`types` |
| `POST /api/sync` | Cookie + 同源 Origin | `202` 建立或加入現有工作 |
| `GET /api/subscription-url` | Cookie | HTTPS 與 webcal 訂閱網址 |
| `GET /calendar/{token}.ics` | 訂閱 token | 見 [ics.md](ics.md) |

所有寫入（POST）都要求 `Origin` 與服務網址相同，否則 `403`。回應帶安全標頭（嚴格 CSP、`no-store`、`nosniff`、`X-Frame-Options: DENY`）。完整行為見 [Service 技術參考](../service/cloudflare/docs/reference.md#http-介面)。

### `GET /api/activities`

```json
{
  "courses": [{ "id": 128027, "name": "…", "academic_year_id": 114 }],
  "activities": [ /* Activity，見 database.md */ ],
  "calendarEvents": [
    { "uid": "c128027-activities-884252-deadline@tronclass-calendar",
      "start": "2026-09-16T14:59:00.000Z", "end": "2026-09-16T15:59:00.000Z",
      "allDay": false, "durationMs": 518400000 }
  ],
  "publishedAt": "2026-12-19T00:00:00.000Z"
}
```

- `calendarEvents` 與 ICS 使用同一批事件，只回傳排程所需欄位，所以網頁月曆和訂閱的時間一致。
- `courses` 篩選同時作用在 `activities` 與 `calendarEvents`。
- 尚無快照時 `publishedAt` 為 `null`。

### `GET /api/status`

```json
{
  "lastAttempt": "…", "lastCompleteSuccess": "…", "publishedAt": "…", "lastError": null,
  "sources": [ /* SourceStatus */ ],
  "warnings": [{ "activity": "128027:activities:884252", "messages": ["…"] }],
  "job": { "id": "uuid", "startedAt": "…", "requests": 12 },
  "progress": { "total": 66, "done": 12, "failed": 0 },
  "intervalMinutes": 30,
  "stale": false
}
```

- `job` 為 `null` 代表閒置。
- `progress`：目前 job 的任務數、已完成與失敗數。
- `stale`：沒有快照，或快照超過兩個同步間隔。

### `POST /api/sync`

```json
{ "jobId": "uuid", "joined": false }
```

`joined: true` 表示已有進行中的工作，這次請求加入它。缺少有效 Secrets 時回 `503` 與 `{ "error": "…" }`。

### `GET /api/subscription-url`

回傳固定篩選的網址：

```json
{ "https": "https://…/calendar/{token}.ics?…", "webcal": "webcal://…" }
```

## 網頁端的資料處理

- 時間依 **Asia/Taipei** 顯示；日期分組以 UTC+8 計算（`taipeiDate()`）。
- 活動說明是 HTML，由 `public/sanitize.js` 以 DOM 白名單過濾後才渲染，與 ICS 的純文字轉換是兩套邏輯。
- 說明內的連結以 `https://eclass.yuntech.edu.tw` 為基準解析，`eclassa` 主機改寫為 `eclass`，只接受 `https:`、`http:`、`mailto:`，並加上 `target=_blank`、`rel=noopener noreferrer`。
- 篩選（課程、類型）同時影響列表、月曆與訂閱網址。

## Bookmarklet 資料來源

Bookmarklet 在已登入的 `https://eclass.yuntech.edu.tw` 頁面執行（其他網域會提示先登入），以 `credentials: "include"` 沿用瀏覽器 Cookie，**不使用 `X-SESSION-ID`**，只對同源 TronClass 發請求：

1. `POST /api/my-courses` 取得課程（桌面版端點），只留最新學年度。
2. 逐課 `GET /api/courses/{id}/activities?sub_course_id=0` 與 `GET /api/courses/{id}/exam-list?...`。
3. 在頁面內的 Shadow DOM 面板顯示列表與月曆。

活動與測驗格式與 [api.md](api.md) 相同，但不經過 `normalize()`，欄位直接取用；課程列表則是桌面版格式。與 Service 一樣用已知類型表（`exam`、`forum`、`homework`、`material`、`online_video`、`page`、`questionnaire`、`web_link`）做篩選。細節見 [Bookmarklet 開發](../bookmarklet/docs/development.md)。
