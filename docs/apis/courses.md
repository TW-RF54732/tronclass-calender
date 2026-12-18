# GET /api/users/{user_id}/courses

手機版課程列表。**Service** 以此取得課程 ID 與名稱，之後逐課抓活動與測驗。

## 輸入

認證：`X-SESSION-ID`（見[總覽](../api.md#認證)）。

| 位置 | 名稱 | 值 | 本專案 |
| --- | --- | --- | --- |
| path | `user_id` | 使用者 ID（Secret `TRONCLASS_USER_ID`） | S |
| query | `page` | 頁碼，從 1 開始 | S |
| query | `page_size` | `10` | S |
| query | `sort` | `all` | S |
| query | `keyword` | 空字串 | S |
| query | `normal` | `{"version":7,"apiVersion":"1.1.0"}`（JSON 字串） | S |
| query | `conditions` | 篩選，見下（JSON 字串） | S |
| query | `fields` | 要回傳的欄位，見下 | S |

`conditions`：

```json
{ "role": [], "semester_id": [], "academic_year_id": [],
  "status": ["ongoing", "notStarted"],
  "course_type": [], "effectiveness": [], "published": [], "display_studio_list": false }
```

`fields`：

```text
id,org_id,name,second_name,start_date,end_date,department(id,name),
instructors(id,email,name),grade(name),klass(name),academic_year_id,semester_id,
cover,learning_mode,course_attributes(teaching_class_name,data),public_scope,
course_type,course_code,compulsory,credit,team_teachings(id,name,email)
```

## 輸出

```json
{ "courses": [ { "id": 128027, "name": "…", "academic_year_id": 114 } ],
  "page": 1, "page_size": 10, "pages": 4, "total": 32 }
```

| 欄位 | 型別 | 說明 | 本專案 |
| --- | --- | --- | --- |
| `courses[]` | array | 課程 | S |
| `courses[].id` | int | 課程 ID | S（必要，正整數） |
| `courses[].name` | string | 課程名稱；缺少時用 `display_name`，再缺為「未命名課程」 | S |
| `courses[].academic_year_id` | number | 學年度；取最大者 | S（必要） |
| `courses[].start_date` / `end_date` | string | 課程日期 | — |
| `courses[].instructors[]` | array | 教師 `id,name,email` | — |
| `courses[].department` / `grade` / `klass` | object | 系所、年級、班級 | — |
| `courses[].semester_id`、`course_code`、`credit`、`compulsory`、`course_type` | — | 課程屬性 | — |
| `courses[].learning_mode` | string | 樣本全為 `"freedom"`（手機版獨有） | — |
| `courses[].team_teachings` | array | 協同教學；樣本為空（手機版獨有） | — |
| `courses[].org_id`、`second_name`、`cover`、`public_scope`、`course_attributes` | — | 其他 | — |
| `pages` | int | 總頁數；0–10000，`0` 時 `courses` 須為空 | S（必要） |
| `page`、`page_size`、`total` | int | 分頁資訊 | — |

專案處理：全部分頁讀完 → 取最大 `academic_year_id` → 依 `id` 去重（先選學年，再去重，避免舊學年的重複課程蓋掉新的）。只存 `{ id, name, academic_year_id }`。

## 範例

填入 `X_SESSION_ID`、`USER_ID`，在 `https://eclassa.yuntech.edu.tw` 的 Console 貼上執行（Session 不要提交到 Git）。回傳最新學年度的課程。

```js
const BASE = "https://eclass.yuntech.edu.tw";
const X_SESSION_ID = "";
const USER_ID = "";

const headers = {
  Accept: "application/json, text/plain, */*",
  "Accept-Language": "zh-Hant",
  "X-SESSION-ID": X_SESSION_ID,
  "X-Requested-With": "XMLHttpRequest",
};

async function fetchCourses(page) {
  const url = new URL(`/api/users/${USER_ID}/courses`, BASE);
  url.search = new URLSearchParams({
    page, page_size: 10, sort: "all", keyword: "",
    normal: JSON.stringify({ version: 7, apiVersion: "1.1.0" }),
    conditions: JSON.stringify({ role: [], semester_id: [], academic_year_id: [], status: ["ongoing", "notStarted"], course_type: [], effectiveness: [], published: [], display_studio_list: false }),
    fields: "id,name,academic_year_id,start_date,end_date,instructors(id,name)",
  });
  const res = await fetch(url, { headers, redirect: "manual" });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);           // 401/403/重新導向 = Session 失效
  return res.json();                                             // { courses, page, pages, total, ... }
}

const all = [];
for (let page = 1, pages = 1; page <= pages; page++) {
  const data = await fetchCourses(page);
  all.push(...data.courses);
  pages = data.pages;
}
const year = Math.max(...all.map(c => c.academic_year_id));
const latest = [...new Map(all.filter(c => c.academic_year_id === year).map(c => [c.id, c])).values()];
console.table(latest.map(({ id, name, academic_year_id }) => ({ id, name, academic_year_id })));
```

## 詳細說明

- 樣本：32 門課、4 頁；PC 與 mobile 的第 1 頁共同欄位值與型別完全一致。其餘 3 頁未驗證。
- 與桌面版 [my-courses](my-courses.md) 比：桌面版多 17 個課程狀態／權限欄位與 8 個巢狀欄位，手機版多 `learning_mode`、`team_teachings`。**手機版沒有 `is_closed`、`archived`**，不能沿用依賴它們的篩選。
- 手機版沒有 `display_name`；專案取名稱用 `name ?? display_name`，為兩版共用。
- `start_date`／`end_date` 是課程層級日期，無法提供每週上課時間或作業截止。
- `is_team_teaching`（桌面）與 `team_teachings`（手機）不一定可互換。
- 未驗證：已結束、封存、有協同教師的課程；`status` 其他值。

## 相關資源

- 腳本：[mobile-get-courses.js](../../analyze/elcassa/scripts/mobile-get-courses.js)（單頁）、[mobile-course-data.js](../../analyze/elcassa/scripts/mobile-course-data.js)（完整流程）
- 實驗紀錄：[課程列表比較](../../analyze/elcassa/notes/get-courses-api-comparison.md)、[請求標頭比較](../../analyze/elcassa/notes/request-headers-comparison.md)
- 程式：`service/cloudflare/src/upstream.ts`（`upstreamUrl`、`latestCourses`）
