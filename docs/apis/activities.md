# GET /api/courses/{course_id}/activities

課程的一般活動：作業、討論區、教材、連結、影片、頁面、問卷。**Service 與 Bookmarklet 都使用**，是日曆事件的主要來源之一。

## 輸入

認證：`X-SESSION-ID`（Service）或 Cookie（Bookmarklet）。

| 位置 | 名稱 | 值 | 本專案 |
| --- | --- | --- | --- |
| path | `course_id` | 課程 ID | S、B |
| query | `sub_course_id` | `0`（桌面版與 Bookmarklet 帶；省略時樣本結果相同） | B |
| query | `page`、`page_size` | Service 只在第 2 頁起才帶（`page_size=10`）；樣本沒有分頁 | S |

## 輸出

```json
{ "activities": [ { "id": 884252, "course_id": 128027, "type": "homework", "title": "…",
    "start_time": "2026-09-10T09:00:00Z", "deadline": "2026-09-16T15:59:00Z", "end_time": "2026-09-16T15:59:00Z",
    "data": { "description": "<p>…</p>", "publish_time": null, "announce_score_time": null },
    "inter_score_map": { "start_time": null, "end_time": null },
    "intra_score_map": { "start_time": null, "end_time": null } } ] }
```

頂層只有 `activities`，沒有 `page`、`total`。Service 沒有 `pages` 時視為單頁；有 `pages` 時讀完。

| 欄位 | 型別 | 說明 | 本專案 |
| --- | --- | --- | --- |
| `id` | int | 活動 ID（必要，正整數） | S、B |
| `course_id` | int | 所屬課程；Service 改用請求的課程 | B |
| `type` | string | 活動類型；缺少為 `unknown` | S、B |
| `title` | string | 標題；缺少為「未命名活動」 | S、B |
| `start_time` | ISO UTC / null | 開始 → 「開始」事件 | S、B |
| `deadline` | ISO UTC / null | 作業截止 → 「截止」事件 | S、B |
| `end_time` | ISO UTC / null | 結束；無 `deadline` 時 → 「結束」事件 | S、B |
| `data.description`（或 `description`） | HTML | 活動說明 | S、B |
| `data.publish_time` | ISO / null | 發布時間（僅顯示，不建事件） | S |
| `data.announce_score_time` | ISO / null | 成績公布時間（僅顯示） | S |
| `inter_score_map.start_time/end_time` | ISO / null | 互評時段 → 互評開始／結束事件 | S |
| `intra_score_map.start_time/end_time` | ISO / null | 組內評分時段 → 組內評分開始／結束事件 | S |
| `published`、`is_started`、`is_closed`、`is_in_progress` | bool | 當下狀態快照 | — |
| `uploads` | array | 附件 | — |
| `prerequisites`、`has_assign_student`、`has_assign_group`、`is_assigned_to_all` | — | 先修與指定對象 | — |
| `data` 其他欄位 | object | 依類型變化（作業的 `homework_type`、`score_rule`，連結的 `link` 等） | — |

事件如何由這些欄位產生：見 [ics.md](../ics.md#事件如何產生)。儲存的 `Activity` 欄位：見 [database.md](../database.md#activitiesjsonactivity)。

## 範例

手機版（Session header）：在 `https://eclassa.yuntech.edu.tw` Console 執行，填入 `X_SESSION_ID`、`COURSE_ID`。

```js
const BASE = "https://eclass.yuntech.edu.tw";
const X_SESSION_ID = "";
const COURSE_ID = 0;

const res = await fetch(`${BASE}/api/courses/${COURSE_ID}/activities`, {
  redirect: "manual",
  headers: {
    Accept: "application/json, text/plain, */*",
    "Accept-Language": "zh-Hant",
    "X-SESSION-ID": X_SESSION_ID,
    "X-Requested-With": "XMLHttpRequest",
  },
});
if (!res.ok) throw new Error(`HTTP ${res.status}`);
const { activities } = await res.json();

// 時間轉 Asia/Taipei；deadline 沒有時改看 end_time
const fmt = t => t ? new Date(t).toLocaleString("zh-TW", { timeZone: "Asia/Taipei", hour12: false }) : "—";
console.table(activities.map(a => ({
  id: a.id, type: a.type, title: a.title,
  start: fmt(a.start_time), deadline: fmt(a.deadline), end: fmt(a.end_time),
})));
```

桌面版（Cookie）：在已登入的 `https://eclass.yuntech.edu.tw` 執行，把請求改成：

```js
const res = await fetch(`/api/courses/${COURSE_ID}/activities?sub_course_id=0`, { credentials: "include" });
```

## 詳細說明

**類型與時間欄位**（課程 128027 樣本，21 筆）：

| type | 數量 | 時間 |
| --- | ---: | --- |
| `homework` | 5 | 都有 `deadline`，且等於 `end_time` |
| `forum` | 1 | 有 `end_time`，`deadline` 為 null |
| `material` | 4 | 3 筆只有開始，1 筆無時間 |
| `web_link` | 11 | 9 筆只有開始，2 筆無時間 |

- **只讀 `deadline` 會漏掉討論區**；兩者語意要分開保存。
- 只有 `start_time` 的教材／連結是「開放」事件，不是截止。
- 三個主要時間皆 null 的活動不建立事件，不用發布或附件時間代替。
- 標題「Java Online Test」實際是 `web_link`，不是平台測驗；測驗在 [exam-list](exam-list.md)，**不會**出現在這裡。
- `start_time` 到 `end_time` 是開放窗口，不是「開始作答後限時」。
- `uploads` 的時間是附件時間，不是活動時間；`id` 不要與附件、教師 ID 混用。
- 狀態旗標是回應當下的快照，不能代替個人完成狀態。
- `data.publish_time` 可與 `start_time` 差很多（例：2 月發布、9 月開始）。
- 同一活動的時間會隨快照改變（討論區 `end_time` 改期、作業開始時間調整）；同步以活動 ID 更新，不重複新增。
- 尚無樣本：指定學生／群組、先修限制、非 null 的 `inter/intra_score_map`。

**PC vs mobile**：以 `sub_course_id=0` 與不帶參數得到的 JSON 完全相等（含順序）。與 `sub_course_id` 的正式預設值關係未證明；只涵蓋一門課。

## 相關資源

- 腳本：[mobile-get-activities.js](../../analyze/elcassa/scripts/mobile-get-activities.js)、[course-activities.js](../../analyze/eclass/scripts/course-activities.js)、[all-course-activities.js](../../analyze/eclass/scripts/all-course-activities.js)、[activity-types.js](../../analyze/eclass/scripts/activity-types.js)
- 實驗紀錄：[活動比較](../../analyze/elcassa/notes/get-activities-api-comparison.md)、[桌面活動分析](../../analyze/eclass/notes/activities-analysis.md)
- 程式：`service/cloudflare/src/upstream.ts`（`normalize`）
