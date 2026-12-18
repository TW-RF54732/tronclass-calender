# GET /api/courses/{course_id}/exam-list

課程的測驗列表，含個人繳交摘要與題數。**Service 與 Bookmarklet 都使用**。

## 輸入

認證：`X-SESSION-ID`（Service）或 Cookie（Bookmarklet）。

| 位置 | 名稱 | Service | Bookmarklet |
| --- | --- | --- | --- |
| path | `course_id` | 課程 ID | 同 |
| query | `page` | 從 1 起，讀到 `pages` | 同 |
| query | `page_size` | `10` | `20` |
| query | `conditions` | `{"itemsSortBy":{"predicate":"created_at","reverse":true}}` | `{"itemsSortBy":{"predicate":"module","reverse":false}}` |
| query | `reloadPage` | — | `false` |

`conditions` 的排序只影響順序，不影響內容；請以 `id` 配對，不要用陣列索引。

## 輸出

```json
{ "exams": [ { "id": 57962, "type": "exam", "title": "…",
    "start_time": "2026-09-17T06:10:00Z", "end_time": "2026-09-17T06:25:00Z", "limit_time": null,
    "subjects_count": 10, "submit_times": 3, "submission_count": 1 } ],
  "page": 1, "page_size": 10, "pages": 1, "total": 4, "start": 1, "end": 4 }
```

| 欄位 | 型別 | 說明 | 本專案 |
| --- | --- | --- | --- |
| `id` | int | 測驗 ID（必要，正整數） | S、B |
| `type` | string | 一律 `exam`；Service 固定寫 `exam` | S、B |
| `title` | string | 標題 | S、B |
| `start_time` | ISO UTC | 開放開始 → 「開始」事件 | S、B |
| `end_time` | ISO UTC | 結束 → 「結束」事件（沒有 `deadline` 欄位） | S、B |
| `limit_time` | null / ? | 作答限時；樣本全為 null，單位未確認，原樣保留 | S（僅顯示原值） |
| `subjects_count` | int | 總題數 | S（顯示） |
| `submit_times` | int | 可作答次數（推測） | S（顯示） |
| `submission_count` | int | 已繳交次數 | S（顯示） |
| `description` / `data.description` | HTML | 說明（有則用） | S |
| `data.publish_time`、`data.announce_score_time` | ISO / null | 發布、成績公布（僅顯示） | S |
| `published`、`is_started`、`is_closed`、`is_in_progress` | bool | 狀態快照 | — |
| `score`、`final_score`、`score_percentage`、`score_rule` | string / null | 個人成績 | — **不儲存** |
| `completion_criterion_key`、`completion_criterion_value` | string | 完成條件（`submitted`／`"0"`） | — |
| `makeup_exam_paper`、`make_up_record`、`makeup_exam_submission_count` | — | 補考 | — |
| `announce_answer_status`、`announce_score_status`、`*_time_passed` | — | 答案／成績公布規則 | — |
| `subjects_rule`、`is_ip_constrained`、`limited_ip` | — | 題目與 IP 規則 | — |
| `pages` | int | 總頁數 | S、B（必要） |
| `page`、`page_size`、`total`、`start`、`end` | int | 分頁資訊 | — |

測驗物件**沒有 `course_id`**，所屬課程由請求路徑保留。

## 範例

填入 `X_SESSION_ID`、`COURSE_ID`，在 `https://eclassa.yuntech.edu.tw` Console 執行；依 `pages` 讀完全部分頁。

```js
const BASE = "https://eclass.yuntech.edu.tw";
const X_SESSION_ID = "";
const COURSE_ID = 0;

const headers = {
  Accept: "application/json, text/plain, */*",
  "Accept-Language": "zh-Hant",
  "X-SESSION-ID": X_SESSION_ID,
  "X-Requested-With": "XMLHttpRequest",
};

const exams = [];
for (let page = 1, pages = 1; page <= pages; page++) {
  const url = new URL(`/api/courses/${COURSE_ID}/exam-list`, BASE);
  url.search = new URLSearchParams({
    page, page_size: 10,
    conditions: JSON.stringify({ itemsSortBy: { predicate: "created_at", reverse: true } }),
  });
  const res = await fetch(url, { headers, redirect: "manual" });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  const data = await res.json();
  exams.push(...data.exams);
  pages = data.pages;
}

// 測驗沒有 course_id 與 deadline：課程用 COURSE_ID，結束時間用 end_time
const fmt = t => t ? new Date(t).toLocaleString("zh-TW", { timeZone: "Asia/Taipei", hour12: false }) : "—";
console.table(exams.map(e => ({
  course_id: COURSE_ID, id: e.id, title: e.title,
  start: fmt(e.start_time), end: fmt(e.end_time),
  questions: e.subjects_count, allowed: e.submit_times, submitted: e.submission_count,
})));
```

Bookmarklet 的桌面版寫法（Cookie）：

```js
const params = new URLSearchParams({
  conditions: JSON.stringify({ itemsSortBy: { predicate: "module", reverse: false } }),
  page: "1", page_size: "20", reloadPage: "false",
});
const res = await fetch(`/api/courses/${COURSE_ID}/exam-list?${params}`, { credentials: "include" });
```

## 詳細說明

- 樣本：課程 128027 共 4 個測驗；PC 與 mobile 每個測驗的欄位值完全一致，唯一差異是頂層 `page_size`（20／10）。

| ID | 標題 | 開放窗口 | 題數 |
| --- | --- | --- | ---: |
| 57962 | Review Quiz for Week 1 | 15 分鐘 | 10 |
| 57959 | Week 2 Homework : Java Basics | 約 7 天 | 50 |
| 58229 | Review Quiz for Week 2 (New) | 10 分鐘 | 10 |
| 58235 | Review Quiz for Week 3 | 10 分鐘 | 10 |

- 標題含 Homework 仍是測驗（`type=exam`），不要歸入一般作業。
- 開放窗口 ≠ 開始作答後的個人倒數限時。不能把 `limit_time=null` 當 0 分鐘。
- `submit_times − submission_count` 不能直接當「還能作答」，還受時間與權限影響。
- `is_closed=true` 不代表已繳交（58235 就是已關閉且 `submission_count=0`）。
- `score` 缺少 ≠ 0 分；`final_score=null` ≠ 欄位缺少。成績不存進資料庫、不放進 ICS。
- `announce_*_time=null` 不代表沒有公布規則，也不能自行推算答案已公布。
- `makeup_exam_paper` 的 ID 不等於原測驗 ID；有補考卷不代表有補考資格，無足夠時間資料建立補考事件。
- 部分欄位只存在於部分測驗（如 `score`、`makeup_exam_paper`），不要當必填。
- 分頁：樣本總數 4 小於 `page_size`，多頁行為依 `pages` 繼續；未實測多頁課程。

## 相關資源

- 腳本：[mobile-get-exam-list.js](../../analyze/elcassa/scripts/mobile-get-exam-list.js)
- 實驗紀錄：[測驗比較](../../analyze/elcassa/notes/get-exams-api-comparison.md)、[請求標頭比較](../../analyze/elcassa/notes/request-headers-comparison.md)
- 程式：`service/cloudflare/src/upstream.ts`
