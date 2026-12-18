# POST /api/my-courses

桌面版課程列表。**Bookmarklet** 使用（沿用瀏覽器 Cookie）；Service 不用，改用 [courses](courses.md)。

## 輸入

認證：Cookie。

Header：`Content-Type: application/json;charset=utf-8`。

Body（Bookmarklet 實際送出）：

```json
{
  "fields": "academic_year_id,display_name,id",
  "page": 1,
  "page_size": 10,
  "conditions": { "status": ["ongoing", "notStarted"], "keyword": "", "classify_type": "recently_started", "display_studio_list": false },
  "showScorePassedStatus": false
}
```

| 欄位 | 說明 | 本專案 |
| --- | --- | --- |
| `fields` | 只要 `academic_year_id,display_name,id` | B |
| `page`、`page_size` | 分頁，`page_size=10` | B |
| `conditions.status` | `["ongoing","notStarted"]` | B |
| `conditions.keyword` / `classify_type` / `display_studio_list` | 空字串／`recently_started`／`false` | B |
| `showScorePassedStatus` | `false` | B |

## 輸出

結構與 [courses](courses.md#輸出) 相同（`courses`、`page`、`page_size`、`pages`、`total`），欄位受 `fields` 限制。

| 欄位 | 說明 | 本專案 |
| --- | --- | --- |
| `courses[].id` | 課程 ID | B（必要） |
| `courses[].display_name` | 顯示名稱，用於下拉選單與標題 | B |
| `courses[].academic_year_id` | 學年度；取最大者 | B（必要） |
| `pages` | 總頁數，須為非負整數 | B（必要） |

Bookmarklet 驗證：`courses` 是陣列、`pages` 是整數 ≥ 0、每筆 `id` 為正整數且 `academic_year_id` 有限。

## 範例

在已登入的 `https://eclass.yuntech.edu.tw` 頁面 Console 貼上執行；沿用瀏覽器 Cookie，不需要 Session。

```js
async function fetchPage(page) {
  const res = await fetch("/api/my-courses", {
    method: "POST",
    credentials: "include",
    headers: { Accept: "application/json, text/plain, */*", "Content-Type": "application/json;charset=utf-8" },
    body: JSON.stringify({
      fields: "academic_year_id,display_name,id",
      page, page_size: 10,
      conditions: { status: ["ongoing", "notStarted"], keyword: "", classify_type: "recently_started", display_studio_list: false },
      showScorePassedStatus: false,
    }),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.json();   // { courses, page, pages, total, ... }
}

const all = [];
for (let page = 1, pages = 1; page <= pages; page++) {
  const data = await fetchPage(page);
  all.push(...data.courses);
  pages = data.pages;
}
const year = Math.max(...all.map(c => c.academic_year_id));
console.table(all.filter(c => c.academic_year_id === year));
```

## 詳細說明

- 完整輸出（未限制 `fields`）比手機版多的欄位：`archived`、`is_closed`、`is_started`、`allow_clone`、`audit_remark`、`audit_status`、`can_withdraw_course`、`created_user`、`imported_from`、`is_instructor`、`display_name`、`is_default_course_cover`、`small_cover`、`is_team_teaching`、`org`、`study_completeness`、`user_stick_course_record`，以及 `course_attributes` 與 `grade`、`klass` 內的額外欄位、教師 `avatar_small_url`。
- 手機版 `X-SESSION-ID` 是否被此端點接受**未驗證**；[mobile-my-courses.js](../../analyze/elcassa/scripts/mobile-my-courses.js) 提供測試用版本。
- `Content-Length` 等是由瀏覽器自動帶，不需手動設定。

## 相關資源

- 腳本：[mobile-my-courses.js](../../analyze/elcassa/scripts/mobile-my-courses.js)、[my-courses.js](../../analyze/eclass/scripts/my-courses.js)
- 實驗紀錄：[課程列表比較](../../analyze/elcassa/notes/get-courses-api-comparison.md)
- 程式：`bookmarklet/src/bookmarklet.js`
