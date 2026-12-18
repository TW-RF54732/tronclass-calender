# 上游 API 與抓取格式

來源站台：`https://eclass.yuntech.edu.tw`。以下依 `service/cloudflare/src/upstream.ts` 與 `analyze/` 的研究筆記整理；結論來自單一帳號、單一課程樣本，不是官方規格。

## 認證

手機版 API 使用 header，不需要 Cookie：

```http
GET /api/users/{user_id}/courses?... HTTP/1.1
Host: eclass.yuntech.edu.tw
Accept: application/json, text/plain, */*
Accept-Language: zh-Hant
X-SESSION-ID: <session>
X-Requested-With: XMLHttpRequest
```

- 請求用 `redirect: "manual"`。401／403／3xx 與 `text/html` 回應都視為認證失效，**不是**空資料。
- 桌面版（`analyze/eclass/`）使用 Cookie 與 `POST /api/my-courses`，Service 不使用。
- 哪些 header 是必要的尚未逐一驗證。

## 端點

| 用途 | 方法與路徑 | 回應陣列鍵 | 分頁 |
| --- | --- | --- | --- |
| 課程列表 | `GET /api/users/{user_id}/courses` | `courses` | 有（`pages`） |
| 一般活動 | `GET /api/courses/{course_id}/activities` | `activities` | 樣本無分頁資訊 |
| 測驗列表 | `GET /api/courses/{course_id}/exam-list` | `exams` | 有（`pages`） |
| 測驗設定（研究用） | `GET /api/courses/{course_id}/exams` | `exams` | 無 |
| 桌面課程列表（研究用） | `POST /api/my-courses` | `courses` | 有 |

Service 只用前三個。`/exams` 提供防作弊、離開視窗等設定與課程編排欄位，但沒有繳交摘要與題數，不納入同步。

### 查詢參數

| 端點 | 參數 |
| --- | --- |
| courses | `page`、`page_size=10`、`sort=all`、`keyword=`、`normal={"version":7,"apiVersion":"1.1.0"}`、`conditions`、`fields` |
| activities | 第 1 頁不帶參數；若回應有 `pages` 且需要後續頁才帶 `page`、`page_size=10` |
| exam-list | `page`、`page_size=10`、`conditions={"itemsSortBy":{"predicate":"created_at","reverse":true}}` |

`courses` 的 `conditions`：

```json
{
  "role": [], "semester_id": [], "academic_year_id": [],
  "status": ["ongoing", "notStarted"],
  "course_type": [], "effectiveness": [], "published": [],
  "display_studio_list": false
}
```

`fields`（逗號分隔，括號為巢狀）：

```text
id,org_id,name,second_name,start_date,end_date,department(id,name),
instructors(id,email,name),grade(name),klass(name),academic_year_id,semester_id,
cover,learning_mode,course_attributes(teaching_class_name,data),public_scope,
course_type,course_code,compulsory,credit,team_teachings(id,name,email)
```

## 回應格式

### 課程列表

```json
{
  "courses": [
    { "id": 128027, "name": "…", "academic_year_id": 114, "start_date": "…", "end_date": "…",
      "instructors": [{ "id": 0, "name": "…", "email": "…" }], "learning_mode": "freedom",
      "team_teachings": [] }
  ],
  "page": 1, "page_size": 10, "pages": 4, "total": 32
}
```

與桌面版 `my-courses` 相比：共同欄位值相同；桌面版多出狀態、權限、`display_name` 等欄位，手機版多出 `learning_mode`、`team_teachings`。因此 Service 取名稱時用 `name ?? display_name`。

### 活動

```json
{
  "activities": [
    { "id": 884252, "course_id": 128027, "type": "homework", "title": "…",
      "start_time": "2026-09-10T09:00:00Z", "deadline": "2026-09-16T15:59:00Z", "end_time": "2026-09-16T15:59:00Z",
      "published": true, "is_started": true, "is_closed": true, "is_in_progress": false,
      "data": { "description": "<p>…</p>", "publish_time": null, "announce_score_time": null },
      "uploads": [], "prerequisites": [],
      "inter_score_map": { "start_time": null, "end_time": null },
      "intra_score_map": { "start_time": null, "end_time": null } }
  ]
}
```

| `type` | 時間欄位 |
| --- | --- |
| `homework` | `start_time`、`deadline`（等於 `end_time`） |
| `forum` | `start_time`、`end_time`（`deadline` 為 null） |
| `material`、`web_link` 等 | 多數只有 `start_time`，部分三者皆 null |

注意：

- 時間是帶 `Z` 的 UTC ISO 8601 字串；null 不代表「尚未開放」。
- 活動 `data` 依類型而異，不能假設固定結構。
- 標題含 "Test" 的活動可能是 `web_link`，不要用標題判斷類型。
- 已知類型：`exam`、`forum`、`homework`、`material`、`online_video`、`page`、`questionnaire`、`web_link`。

### 測驗列表

```json
{
  "exams": [
    { "id": 57962, "type": "exam", "title": "…",
      "start_time": "…", "end_time": "…", "limit_time": null,
      "subjects_count": 10, "submit_times": 3, "submission_count": 1,
      "published": true, "is_started": true, "is_closed": true }
  ],
  "page": 1, "page_size": 10, "pages": 1, "total": 4, "start": 1, "end": 4
}
```

- 測驗物件沒有 `course_id`，也沒有 `deadline`；課程從請求路徑保留，結束時間讀 `end_time`。
- `limit_time` 樣本全為 null，單位與規則未確認，原樣保留。
- `submit_times` 疑為允許次數、`submission_count` 為已繳交次數，仍屬推測。
- 成績欄位（`score`、`final_score`）不會被儲存。

## 抓取流程

```text
GET courses (全部分頁)
  └─ 取最大 academic_year_id，依 course id 去重
       └─ 每門課各一個任務：
            ├─ activities
            └─ exam-list (全部分頁)
```

- 一次 Job 的任務存在 SQLite，每頁完成就保存游標；alarm 每批最多 40 次請求或 60 秒。
- 單次請求逾時 30 秒。
- 間隔由 `POLL_INTERVAL_MINUTES`（≥5 且為 5 的倍數，預設 30）控制。自架版設定用 `fetch_interval`（秒）。

### 回應驗證

任一條件不符就視為來源失敗，不當成空列表：

- 回應必須是 JSON 物件，且含對應陣列鍵。
- `pages` 為 0–10000 的整數；`pages=0` 時陣列必須為空。`activities` 沒有 `pages` 時視為 1。
- 每筆 `id` 為正整數；課程另需有數值的 `academic_year_id`。

## 正規化：`Activity`

`normalize()` 只複製日曆需要的欄位；憑證與其他個資即使上游新增也不會被存。

| 欄位 | 來源 |
| --- | --- |
| `id`、`title` | 原樣（標題缺少時 `未命名活動`） |
| `course_id`、`course_name` | 取自課程列表，不讀活動內的 |
| `source` | `activities` 或 `exam-list` |
| `type` | `exam-list` 固定為 `exam`；否則取 `type`（缺少為 `unknown`） |
| `description` | `data.description`，其次 `description`，否則空字串 |
| `url` | 見下 |
| `start_time`、`deadline`、`end_time`、`limit_time`、`submit_times`、`submission_count`、`subjects_count` | 有該鍵才複製 |
| `publish_time`、`announce_score_time` | `data.*`，其次頂層，否則 `null` |
| `inter_score_map`、`intra_score_map` | 只留 `start_time`、`end_time` |

活動網址：

| 來源 | 格式 |
| --- | --- |
| `activities` | `https://eclass.yuntech.edu.tw/course/{course_id}/learning-activity#/{id}` |
| `exam-list` | `https://eclass.yuntech.edu.tw/course/{course_id}/exam#/{id}` |

## 研究腳本與原始筆記

- [手機 API 腳本](../analyze/elcassa/scripts/README.md)（貼到 Console 執行）
- [課程列表比較](../analyze/elcassa/notes/get-courses-api-comparison.md)
- [活動比較](../analyze/elcassa/notes/get-activities-api-comparison.md)
- [測驗比較](../analyze/elcassa/notes/get-exams-api-comparison.md)
- [請求標頭比較](../analyze/elcassa/notes/request-headers-comparison.md)
