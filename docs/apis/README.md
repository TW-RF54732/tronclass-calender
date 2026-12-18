# API 規格

每支 API 一份文件，結構相同：

1. **概要**：用途、誰在用。
2. **輸入**：方法、路徑、query／body、header。
3. **輸出**：頂層結構與欄位表，「本專案」欄標出用到的資料。
4. **範例**：可貼到 Console 執行的 `fetch` 示範。
5. **詳細說明**：樣本觀察、陷阱、尚未驗證項目。
6. **相關資源**：腳本與實驗紀錄。

「本專案」欄標記：**S** = Service 使用、**B** = Bookmarklet 使用、**—** = 未使用。

| 文件 | API |
| --- | --- |
| [courses.md](courses.md) | `GET /api/users/{user_id}/courses` |
| [my-courses.md](my-courses.md) | `POST /api/my-courses` |
| [activities.md](activities.md) | `GET /api/courses/{course_id}/activities` |
| [exam-list.md](exam-list.md) | `GET /api/courses/{course_id}/exam-list` |
| [exams.md](exams.md) | `GET /api/courses/{course_id}/exams` |

總覽見 [../api.md](../api.md)。
