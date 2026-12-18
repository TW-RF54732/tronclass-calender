# GET /api/courses/{course_id}/exams

測驗的設定與課程編排資料。**本專案未使用**，僅研究；日曆所需資訊 [exam-list](exam-list.md) 已足夠。

## 輸入

| 位置 | 名稱 | 說明 |
| --- | --- | --- |
| path | `course_id` | 課程 ID |
| query | — | 樣本不帶任何 query |

認證：樣本使用 `X-SESSION-ID` 與 `X-Requested-With`、`Origin`，無 Cookie。

## 輸出

```json
{ "exams": [ { "id": 57962, "type": "exam", "title": "…", "start_time": "…", "end_time": "…", "limit_time": null, "…": "…" } ] }
```

頂層只有 `exams`，沒有分頁資訊。以下欄位都**不被本專案使用**。

| 分類 | 欄位 |
| --- | --- |
| 與 exam-list 相同 | `id`、`type`、`title`、`start_time`、`end_time`、`limit_time`、`publish_time`、`announce_*` 等 |
| 限制與操作 | `check_submit_ip_consistency`、`disable_copy_paste`、`disable_devtool`、`disable_right_click`、`enable_anti_cheat`、`enable_invigilation`、`is_fullscreen_mode`、`is_leaving_window_constrained`、`is_leaving_window_timeout`、`leaving_window_limit`、`leaving_window_timeout`、`limit_answer_on_signle_client`、`limit_short_answer_upload` |
| 先修與模式 | `enable_exam_prerequisite`、`exam_prerequisite`、`is_practice_mode` |
| 內容與設定 | `data`、`description`、`default_options_layout` |
| 提交關聯 | `exam_submissions` |
| 編排 | `created_at`、`module_id`、`module_sort`、`sort`、`syllabus_id`、`syllabus_sort`、`teaching_model`、`unique_key`、`using_phase`、`is_opened_catalog` |

`exam-list` 有而此端點沒有：`score`、`final_score`、`submission_count`、`subjects_count`、`makeup_exam_paper`、`makeup_exam_submission_count`、`has_temporary_submission`、`created_by` 與分頁欄位。

## 範例

僅供研究。填入 `X_SESSION_ID`、`COURSE_ID`，在 `https://eclassa.yuntech.edu.tw` Console 執行。

```js
const BASE = "https://eclass.yuntech.edu.tw";
const X_SESSION_ID = "";
const COURSE_ID = 0;

const res = await fetch(`${BASE}/api/courses/${COURSE_ID}/exams`, {
  redirect: "manual",
  headers: {
    Accept: "application/json, text/plain, */*",
    "Accept-Language": "zh-Hant",
    "X-SESSION-ID": X_SESSION_ID,
    "X-Requested-With": "XMLHttpRequest",
  },
});
if (!res.ok) throw new Error(`HTTP ${res.status}`);
const { exams } = await res.json();
console.table(exams.map(e => ({
  id: e.id, title: e.title,
  anti_cheat: e.enable_anti_cheat,
  leaving_limit: e.leaving_window_limit,
  signle_client: e.limit_answer_on_signle_client,   // 原始 API 拼字
})));
```

## 詳細說明

- 兩端點是不同視角，不是完整版／精簡版：`exam-list` 偏列表與個人結果，`exams` 偏設定與編排。以 ID 配對後共同欄位值與型別無差異。
- `limit_answer_on_signle_client` 的 `signle` 是原始拼字，不要改成 `single`。
- 樣本中三個測驗 `enable_anti_cheat`、全螢幕與離開視窗限制為 true，`leaving_window_limit=3`、`leaving_window_timeout=15`；單位與實際行為未確認，**不是作答限時**。這是回傳設定，未測試瀏覽器是否執行。
- `data` 內的狀態用數字，頂層用字串（`data.default_options_layout=2` ↔ `"vertical"`、`data.announce_score_status=1` ↔ `"immediate_announce"`）；不是完整 enum。
- `exam_submissions` 樣本是與測驗 ID 相同的數字；是提交紀錄 ID 或測驗 ID、多次繳交如何表示未知。
- 若合併兩端點，不要用此端點缺少的欄位把 `score`、`submission_count` 覆寫成 null 或 0。
- 只有一份擷取，沒有獨立 PC 版可逐欄比對；使用者觀察 PC／mobile 回傳值相同、headers 不同。

## 相關資源

- 腳本：[mobile-get-exams.js](../../analyze/elcassa/scripts/mobile-get-exams.js)
- 實驗紀錄：[測驗比較](../../analyze/elcassa/notes/get-exams-api-comparison.md#新增樣本clear_examstxtexams)
