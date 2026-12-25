---
name: taiwan-water-quality
description: "Computes Taiwan River Pollution Index (RPI), reservoir Carlson Trophic State Index (CTSI), and surface-water classification (Class A-E) from user-supplied measurements, with batch support. 使用者給DO/BOD5/SS/氨氮要算RPI、給透明度/葉綠素a/總磷要算CTSI、要對照地面水體甲~戊類，或批次算多測站水質時。Use for RPI/CTSI computation and Taiwan surface-water class checks."
---

# 台灣水質指標 RPI / CTSI 計算（taiwan-water-quality）

**Taiwan Water Quality RPI/CTSI Calculator** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-water-quality

## 用途與觸發時機 / Purpose & when to use

依環境部公開標準：RPI四項積分分級、CTSI三參數TSI平均分級、地面水體分類逐項對照、批次（上限1000列）。Reference calculation only; no live monitoring feed.

觸發：使用者給DO/BOD5/SS/氨氮要算RPI、給透明度/葉綠素a/總磷要算CTSI、要對照地面水體甲~戊類，或批次算多測站水質時。Use for RPI/CTSI computation and Taiwan surface-water class checks.

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-water-quality.git
cd taiwan-water-quality
cargo run --release   # http://127.0.0.1:8903
# 或下載 GitHub Releases 的 Linux x86_64 binary 直接執行（若該 repo 有 release）
curl http://127.0.0.1:8903/health   # 先確認服務已啟動
```

環境變數 / Environment: `PORT`（預設8903）、`IDLE_TIMEOUT_SECS`（預設600，0停用）。注意健康檢查是`/health`，不是`/api/health`。

服務僅綁 `127.0.0.1:8903`、無登入。Agent 呼叫前先打健康檢查；連不上時先啟動服務（或確認 socket activation），不要假造結果。The service binds localhost only; health-check before calling and never fabricate results if it is down.

## API 端點 / API endpoints

完整說明見 [docs/API.md](docs/API.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（本 repo 未內建 MCP server，以 HTTP 呼叫為準）。

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 網頁介面 Web UI | - | HTML |
| GET | `/health` | 健康檢查 | - | `{"ok":true,"service":"taiwan-water-quality"}` |
| POST | `/api/rpi` | 河川污染指數RPI | `do_mg_l,bod5_mg_l,ss_mg_l,nh3n_mg_l`皆必填、有限且>=0 | JSON {rpi,level,points{do,bod5,ss,nh3n},inputs} |
| POST | `/api/ctsi` | 水庫卡爾森指數CTSI | `sd_m,chla_ug_l,tp_ug_l`皆必填、有限且>0 | JSON {ctsi,level,tsi{sd,chla,tp},single_parameter,inputs}；<40貧養/40-50普養/>50優養 |
| POST | `/api/classify` | 地面水體分類對照（甲~戊/A-E） | `ph,do_mg_l,bod5_mg_l,ss_mg_l,nh3n_mg_l,tp_mg_l`至少一項、>=0、ph<=14 | JSON {best_class（null=超戊類）,beyond_class_e,classes[{class,pass,items}],note} |
| POST | `/api/batch` | 批次計算（<=1000列） | `{"rows":[{name必填,do_mg_l?,bod5_mg_l?,ss_mg_l?,nh3n_mg_l?,sd_m?,chla_ug_l?,tp_ug_l?,ph?,tp_mg_l?}]}` | JSON {results[{name,rpi,ctsi,classify}]}；參數不齊該項為null |

## curl 範例 / Examples

```bash
curl http://127.0.0.1:8903/health
curl -X POST http://127.0.0.1:8903/api/rpi -H 'content-type: application/json' -d '{"do_mg_l":5.2,"bod5_mg_l":3.8,"ss_mg_l":35,"nh3n_mg_l":0.8}'
curl -X POST http://127.0.0.1:8903/api/ctsi -H 'content-type: application/json' -d '{"sd_m":1.8,"chla_ug_l":12,"tp_ug_l":35}'
curl -X POST http://127.0.0.1:8903/api/classify -H 'content-type: application/json' -d '{"ph":7.4,"do_mg_l":5.8,"bod5_mg_l":1.6,"ss_mg_l":18,"nh3n_mg_l":0.22,"tp_mg_l":0.04}'
```

## 輸入輸出 / Input & output notes

單位嚴格區分：CTSI的tp_ug_l為µg/L，classify的tp_mg_l為mg/L（batch未給tp_mg_l時以tp_ug_l/1000換算）。網頁批次CSV表頭：name,do,bod,ss,nh3,sd,chla,tp_ug,ph,tp_mg。錯誤回400 JSON。

## 限制 / Limitations

- 計算僅供參考，不取代官方監測判定；不連即時監測資料，輸入由使用者提供。
- 分類只判定有輸入且該類有數值基準者；戊類SS為定性標準不做數值判定；大腸桿菌（統計評定）與附表二健康基準未納入。

## 安全 / Safety

僅綁127.0.0.1、免金鑰、無外部請求。Agent須核對單位（µg/L vs mg/L）再送出，並註明結果為參考分級。

- 不要把任何金鑰/token 寫入本檔、README、程式碼或 commit；需要金鑰時用環境變數或單次請求帶入，範例一律佔位符。Never commit keys/tokens; use environment variables or per-request fields with placeholders in docs.
- 本工具為輔助參考，AI 產出須經使用者專業判斷，不得作為行政處分/正式判定之唯一依據。AI output requires professional human judgment and must not be the sole basis for official decisions.

## 雙語摘要 / Bilingual summary

- 繁體中文：台灣水質指標 RPI / CTSI 計算，本機 Rust axum 服務（`http://127.0.0.1:8903`），端點與限制如上表；先健康檢查、再呼叫、結果附限制說明。
- English: Taiwan Water Quality RPI/CTSI Calculator, a local Rust axum service at `http://127.0.0.1:8903`. Health-check first, call the endpoints above, and report results together with the stated limitations.
