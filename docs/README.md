# 文檔

面向開發與資料的技術文檔。使用與部署說明請看各子專案 README，這裡只記錄「資料長什麼樣子」。

## 索引

| 文件 | 內容 |
| --- | --- |
| [api.md](api.md) | 上游 TronClass API 總覽：功能一覽、認證、資料流，連到規格、腳本與實驗紀錄 |
| [apis/](apis/README.md) | 每支 API 的規格：輸入、輸出、本專案用到的欄位、詳細說明 |
| [database.md](database.md) | Service 的 SQLite（Durable Object）資料表與 JSON 欄位格式 |
| [ics.md](ics.md) | ICS 輸出格式：事件規則、UID、時間換算、範例 |
| [web.md](web.md) | 網頁資料：Service 的 HTTP 介面、回應格式，以及 Bookmarklet 的資料來源 |

## 資料流

```text
TronClass API ──抓取──▶ 正規化 Activity ──▶ SQLite（快照）
 (api.md)                (api.md)            (database.md)
                                                │
                              ┌─────────────────┴───────────────┐
                              ▼                                 ▼
                        CalendarEvent ──▶ ICS 訂閱        /api/activities ──▶ 網頁
                         (ics.md)                              (web.md)
```

1. **抓取**：依序取得課程列表、每門課的活動與測驗列表（[api.md](api.md)）。
2. **正規化**：只保留日曆需要的欄位，轉成 `Activity`。
3. **儲存**：以單一交易發布快照，並依 `Activity` 產生 `CalendarEvent`（[database.md](database.md)）。
4. **輸出**：同一份事件同時供 ICS 訂閱與網頁月曆使用（[ics.md](ics.md)、[web.md](web.md)）。

## 相關程式碼

| 主題 | 位置 |
| --- | --- |
| 上游請求與正規化 | `service/cloudflare/src/upstream.ts` |
| 型別定義 | `service/cloudflare/src/types.ts` |
| 資料表與同步 | `service/cloudflare/src/store.ts` |
| 事件規則與 ICS 渲染 | `service/cloudflare/src/calendar.ts` |
| HTTP 路由 | `service/cloudflare/src/index.ts` |
| 自架版設定 | `service/selfhost/src/config.rs`、`config.json.example` |
| Bookmarklet | `bookmarklet/src/bookmarklet.js` |

## 其他文件

- [Service 技術參考](../service/cloudflare/docs/reference.md)：同步機制與故障判讀。
- [API 研究導覽](../analyze/README.md)：PC／手機 API 比較的原始分析筆記與示範腳本。
- [Bookmarklet 開發](../bookmarklet/docs/development.md)

## 撰寫約定

- 樣本觀察與已驗證的規格分開寫；沒驗證的標明「未驗證」。
- 不放 Session、Cookie、token 或個人成績。
- 欄位名稱照原始 API（包含 `limit_answer_on_signle_client` 這類拼字）。
