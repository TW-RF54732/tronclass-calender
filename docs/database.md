# 資料庫格式

Cloudflare Service 使用一個固定名稱（`personal-calendar`）的 SQLite Durable Object（`CalendarStore`，`service/cloudflare/src/store.ts`）。所有 Cron 與手動同步共用它。

> 自架版（`service/selfhost/`，Rust）目前只有設定載入，尚未實作儲存；本文件不含自架版資料庫。

除 `tasks` 外，資料列大多是「主鍵 + JSON 文字」。JSON 的型別定義在 `service/cloudflare/src/types.ts`。

## 資料表

```sql
CREATE TABLE meta       (key TEXT PRIMARY KEY, json TEXT NOT NULL);
CREATE TABLE tasks      (key TEXT PRIMARY KEY, json TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0, error TEXT);
CREATE TABLE staging    (source TEXT NOT NULL, id TEXT NOT NULL, json TEXT NOT NULL, PRIMARY KEY(source,id));
CREATE TABLE courses    (id INTEGER PRIMARY KEY, json TEXT NOT NULL);
CREATE TABLE activities (source TEXT NOT NULL, id INTEGER NOT NULL, json TEXT NOT NULL, PRIMARY KEY(source,id));
CREATE TABLE events     (uid TEXT PRIMARY KEY, json TEXT NOT NULL, active INTEGER NOT NULL);
CREATE TABLE sources    (key TEXT PRIMARY KEY, json TEXT NOT NULL);
```

| 表 | 性質 | 內容 |
| --- | --- | --- |
| `meta` | 持久 | 單例設定值，見下表 |
| `tasks` | 同步期間 | 待抓取任務與分頁游標，發布後清空 |
| `staging` | 同步期間 | 抓到但尚未發布的原始項目，發布後清空 |
| `courses` | 已發布 | 最新學年度的課程（`Course`） |
| `activities` | 已發布 | 正規化活動（`Activity`） |
| `events` | 已發布 | 日曆事件（`CalendarEvent`），含歷史版本 |
| `sources` | 已發布 | 各來源的最後狀態（`SourceStatus`） |

`active` 為 1 的事件才會輸出。重建事件時先全部設為 0，再把仍存在的設回 1；沒再出現的事件保留 UID 與版本，供之後同一角色再次出現時比較內容。

## `meta` 的鍵

| key | 型別 | 說明 |
| --- | --- | --- |
| `status` | `Status` | 最近嘗試、最近完整成功、發布時間、最近錯誤 |
| `job` | `Job` | 進行中的同步；不存在代表閒置 |
| `warnings` | `{ activity, messages[] }[]` | 事件重建時的時間警告 |
| `sourceHistory` | `SourceStatus[]` | 上次發布的來源狀態，用於失敗時保留舊的 `updatedAt` |
| `calendarFormatVersion` | number | 目前為 5；不符時啟動會用已存活動重建網址與事件 |

## JSON 格式

### `tasks.json`（`Task`）

```json
{ "key": "128027:exam-list", "source": "exam-list", "course": { "id": 128027, "name": "…", "academic_year_id": 114 }, "page": 2 }
```

- `key`：課程為 `courses`；其他為 `{course_id}:{source}`。
- `source`：`courses`、`activities`、`exam-list`。
- `page`：下一個要抓的頁碼。`done=1` 代表完成，`error` 非空代表該來源失敗。

### `staging`

- `source` 欄存任務 `key`，`id` 欄存項目 ID；課程則存 `{academic_year_id}:{id}`，以便先選最新學年再去重。
- `json` 是上游回應中的原始項目。

### `courses.json`（`Course`）

```json
{ "id": 128027, "name": "…", "academic_year_id": 114 }
```

### `activities.json`（`Activity`）

`activities.source` 欄存的是任務 `key`（例如 `128027:activities`），不是單純的 `activities`；`json` 內的 `source` 則是 `activities` 或 `exam-list`。

```ts
interface Activity {
  id: number; course_id: number; course_name: string;
  source: "activities" | "exam-list";
  type: string; title: string; description: string; url: string;
  start_time?: unknown; deadline?: unknown; end_time?: unknown;
  publish_time?: unknown; announce_score_time?: unknown;
  inter_score_map?: { start_time?: unknown; end_time?: unknown };
  intra_score_map?: { start_time?: unknown; end_time?: unknown };
  limit_time?: unknown; submit_times?: unknown;
  submission_count?: unknown; subjects_count?: unknown;
}
```

時間欄位型別為 `unknown`，因為保留上游原值；解析在產生事件時才做（`instant()`）。

### `events.json`（`CalendarEvent`）

```ts
interface CalendarEvent {
  uid: string;          // c{course}-{source}-{id}-{role}@tronclass-calendar
  course: number; type: string;
  summary: string; description: string; url: string;
  start: string; end?: string;   // UTC ISO 8601
  allDay: boolean;               // 目前一律 false
  durationMs?: number;           // 原活動時段長度，供網頁排序標記
  sequence: number;              // 內容變更才 +1
  modified: string;              // 最後變更時間
}
```

### `sources.json`（`SourceStatus`）

```json
{ "key": "128027:activities", "course_id": 128027, "course_name": "…", "source": "activities", "updatedAt": "2026-12-19T00:00:00.000Z", "error": null }
```

- `key` 還有兩個特殊值：`courses`（課程列表）與 `authentication`（認證失敗）。
- 來源失敗時 `updatedAt` 保留上次成功時間，`error` 為原因。

### `meta.status`（`Status`）與 `meta.job`（`Job`）

```json
{ "lastAttempt": "…", "lastCompleteSuccess": "…", "publishedAt": "…", "lastError": null }
{ "id": "uuid", "startedAt": "…", "requests": 12 }
```

只有所有來源成功才更新 `lastCompleteSuccess`。

## 發布交易

同步完成時以單一 `transactionSync` 完成：

1. 以 `staging` 的課程選出最新學年度。
2. 刪除已不在課程列表中的來源活動。
3. 重寫 `courses` 與 `sources`。
4. 成功的來源：刪除舊活動、寫入正規化後的新活動；失敗的來源保留舊活動。
5. 重建 `events`（見 [ics.md](ics.md)）。
6. 更新 `status`、`sourceHistory`，並清除 `job`、`tasks`、`staging`。

alarm 重複執行時，不是接續已存的游標，就是看不到 job，不會重複發布。

## 資料不存什麼

Session、使用者 ID 以外的憑證、成績、完整上游回應（僅 `staging` 暫存，發布後清空）。Session、使用者 ID、網頁密鑰、訂閱 token 都在 Worker Secrets，不在資料庫。
