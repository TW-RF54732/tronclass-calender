# TronClass API 總覽

站台 `https://eclass.yuntech.edu.tw`。本文件是 API 的功能概略與索引；每支 API 的規格（輸入、輸出、本專案用到的欄位）在 [`apis/`](apis/)，可貼到 Console 的腳本在 `analyze/`，實驗紀錄在各 `notes/`。

> 以下皆由單一帳號、單一課程樣本推得，不是官方規格。

## API 一覽

「本專案」欄：**Service** = Cloudflare Worker 同步；**Bookmarklet** = 瀏覽器書籤；— = 僅研究。

| API | 功能 | 本專案 | 規格 | JS 腳本 | 實驗紀錄 |
| --- | --- | --- | --- | --- | --- |
| `GET /api/users/{user_id}/courses` | 課程列表（手機版） | Service | [courses](apis/courses.md) | [mobile-get-courses.js](../analyze/elcassa/scripts/mobile-get-courses.js) | [課程列表比較](../analyze/elcassa/notes/get-courses-api-comparison.md) |
| `POST /api/my-courses` | 課程列表（桌面版） | Bookmarklet | [my-courses](apis/my-courses.md) | [mobile-my-courses.js](../analyze/elcassa/scripts/mobile-my-courses.js)、[my-courses.js](../analyze/eclass/scripts/my-courses.js) | [課程列表比較](../analyze/elcassa/notes/get-courses-api-comparison.md) |
| `GET /api/courses/{course_id}/activities` | 一般活動（作業、討論、教材、連結…） | 兩者 | [activities](apis/activities.md) | [mobile-get-activities.js](../analyze/elcassa/scripts/mobile-get-activities.js)、[course-activities.js](../analyze/eclass/scripts/course-activities.js) | [活動比較](../analyze/elcassa/notes/get-activities-api-comparison.md)、[桌面活動分析](../analyze/eclass/notes/activities-analysis.md) |
| `GET /api/courses/{course_id}/exam-list` | 測驗列表與個人繳交摘要 | 兩者 | [exam-list](apis/exam-list.md) | [mobile-get-exam-list.js](../analyze/elcassa/scripts/mobile-get-exam-list.js) | [測驗比較](../analyze/elcassa/notes/get-exams-api-comparison.md) |
| `GET /api/courses/{course_id}/exams` | 測驗設定與課程編排 | — | [exams](apis/exams.md) | [mobile-get-exams.js](../analyze/elcassa/scripts/mobile-get-exams.js) | [測驗比較](../analyze/elcassa/notes/get-exams-api-comparison.md) |

其他腳本：

| 腳本 | 用途 |
| --- | --- |
| [mobile-course-data.js](../analyze/elcassa/scripts/mobile-course-data.js) | 完整流程：課程 → 活動 → 測驗，輸出表格 |
| [api-requests.js](../analyze/elcassa/scripts/api-requests.js) | 單一腳本選擇 courses／activities／exam-list／exams |
| [all-course-activities.js](../analyze/eclass/scripts/all-course-activities.js)、[activity-types.js](../analyze/eclass/scripts/activity-types.js) | 桌面版探測 |
| [腳本使用說明](../analyze/elcassa/scripts/README.md) | 如何填 `X_SESSION_ID`、`USER_ID` 並執行 |

其他實驗紀錄：[請求標頭比較](../analyze/elcassa/notes/request-headers-comparison.md)、[研究紀錄](../analyze/elcassa/notes/research-log.md)。

## 認證

| 版本 | 方式 | 使用者 |
| --- | --- | --- |
| 手機版 | header `X-SESSION-ID: <session>`，加 `X-Requested-With: XMLHttpRequest` | Service |
| 桌面版 | 瀏覽器 Cookie（`credentials: "include"`） | Bookmarklet |

- 兩邊實際 API Host 都是 `eclass.yuntech.edu.tw`（手機網頁入口是 `eclassa`，API 路徑在該 host 會收到 HTML）。
- 401／403／3xx 或 `text/html` 回應都代表認證失效，不是空資料。
- 哪些 header 必要、Session 有效期限未驗證。

Service 完整請求 header：

```http
Accept: application/json, text/plain, */*
Accept-Language: zh-Hant
X-SESSION-ID: <session>
X-Requested-With: XMLHttpRequest
```

## 資料流

```text
courses ── 取最大 academic_year_id、依 id 去重
   └─ 每門課：
        ├─ activities  ─▶ Activity (source=activities)
        └─ exam-list   ─▶ Activity (source=exam-list, type=exam)
```

- 活動與測驗是不同集合，分開抓取再合併，UID 與資料表主鍵都含來源。
- 測驗物件沒有 `course_id`，課程從請求路徑保留。
- 活動網址：`/course/{course_id}/learning-activity#/{id}`；測驗：`/course/{course_id}/exam#/{id}`。

## 回應驗證（Service）

任一不符視為來源失敗，不當成空列表：

- 回應是 JSON 物件，含對應陣列鍵（`courses`／`activities`／`exams`）。
- `pages` 為 0–10000 整數；`pages=0` 時陣列須為空；`activities` 沒有 `pages` 時視為 1。
- 每筆 `id` 為正整數；課程另需數值 `academic_year_id`。

## 正規化成 `Activity`

只複製日曆需要的欄位；憑證、成績與其他個資不會被存。各欄位來源見 [activities](apis/activities.md#本專案使用的欄位) 與 [exam-list](apis/exam-list.md#本專案使用的欄位)，儲存格式見 [database.md](database.md#activitiesjsonactivity)。

## 通用注意事項

- 時間是帶 `Z` 的 UTC ISO 8601；`null` 不代表尚未開放。
- 欄位缺少 ≠ `null` ≠ `false`，保留區別。
- 依 `type` 分類，不用標題判斷。已知類型：`exam`、`forum`、`homework`、`material`、`online_video`、`page`、`questionnaire`、`web_link`。
- 狀態欄位（`published`、`is_closed`…）是回應當下的快照，不是個人完成狀態。
