# MCP 調用說明 / MCP Invocation — taiwan-water-quality

台灣水質指標 RPI / CTSI 計算 / Taiwan Water Quality RPI/CTSI Calculator · Creator: HHHuang · MIT

## 現況（誠實標示）/ Current state

**本 repo 未內建 MCP server**，也未發布 MCP 套件。服務本體是本機 HTTP（Rust axum，`http://127.0.0.1:8903`）；AI Agent 目前應直接以 HTTP/curl 呼叫（見 [../SKILL.md](../SKILL.md) 與 [../docs/API.md](../docs/API.md)）。若你的 MCP host 需要 tool 介面，可用任一通用 HTTP-to-MCP wrapper 把下表端點逐一映射為 tool；映射是呼叫端設定，不是本 repo 提供的程式。

**This repo does not ship an MCP server.** Call the local HTTP API directly, or map the endpoints below to tools with a generic HTTP-to-MCP wrapper on the caller side.

## 建議 tool 映射 / Suggested tool mapping

| Tool 名稱（建議） | 對應 HTTP | 用途 |
|---|---|---|
| `taiwan_water_quality_get_health` | GET `/health` | 健康檢查 |
| `taiwan_water_quality_post_api_rpi` | POST `/api/rpi` | 河川污染指數RPI |
| `taiwan_water_quality_post_api_ctsi` | POST `/api/ctsi` | 水庫卡爾森指數CTSI |
| `taiwan_water_quality_post_api_classify` | POST `/api/classify` | 地面水體分類對照（甲~戊/A-E） |
| `taiwan_water_quality_post_api_batch` | POST `/api/batch` | 批次計算（<=1000列） |

## Wrapper 設定要點 / Wrapper configuration notes

- Base URL 固定 `http://127.0.0.1:8903`；先以 `GET /health` 健康檢查，服務未啟動時回報錯誤，不要回傳假造資料。
- Tool 的 input schema 直接採 [../docs/API.md](../docs/API.md) 表格的「輸入」欄；輸出原樣回傳 JSON/CSV/GeoJSON，錯誤時回傳 HTTP 狀態碼與錯誤訊息。
- 寫入型端點（POST/PUT）若有覆寫或持久化效果，wrapper 應標示為需確認操作，不要自動重試。
- 金鑰類參數（如有）只能由使用者當次提供或經環境變數注入 wrapper，**不得**寫入 wrapper 設定檔後 commit、不得寫入本 repo 任何檔案；文件與範例一律佔位符。
- 服務僅綁 127.0.0.1；wrapper 與服務應在同一台機器，不要為了遠端 MCP 把服務改綁公網位址。

## 直接呼叫範例 / Direct call examples

```bash
curl http://127.0.0.1:8903/health
curl -X POST http://127.0.0.1:8903/api/rpi -H 'content-type: application/json' -d '{"do_mg_l":5.2,"bod5_mg_l":3.8,"ss_mg_l":35,"nh3n_mg_l":0.8}'
curl -X POST http://127.0.0.1:8903/api/ctsi -H 'content-type: application/json' -d '{"sd_m":1.8,"chla_ug_l":12,"tp_ug_l":35}'
curl -X POST http://127.0.0.1:8903/api/classify -H 'content-type: application/json' -d '{"ph":7.4,"do_mg_l":5.8,"bod5_mg_l":1.6,"ss_mg_l":18,"nh3n_mg_l":0.22,"tp_mg_l":0.04}'
```

## 限制 / Limitations

- 計算僅供參考，不取代官方監測判定；不連即時監測資料，輸入由使用者提供。
- 分類只判定有輸入且該類有數值基準者；戊類SS為定性標準不做數值判定；大腸桿菌（統計評定）與附表二健康基準未納入。
