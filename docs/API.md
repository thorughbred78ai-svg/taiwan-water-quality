# API 說明 / API Reference — taiwan-water-quality

台灣水質指標 RPI / CTSI 計算 / Taiwan Water Quality RPI/CTSI Calculator · Creator: HHHuang · MIT

Base URL: `http://127.0.0.1:8903`（僅綁 127.0.0.1、無登入、無需 Authorization header；個別端點的金鑰需求見下表與限制）

依環境部公開標準：RPI四項積分分級、CTSI三參數TSI平均分級、地面水體分類逐項對照、批次（上限1000列）。Reference calculation only; no live monitoring feed.

## 啟動 / Run

```bash
cargo run --release   # http://127.0.0.1:8903
curl http://127.0.0.1:8903/health
```

環境變數 / Environment: `PORT`（預設8903）、`IDLE_TIMEOUT_SECS`（預設600，0停用）。注意健康檢查是`/health`，不是`/api/health`。

## 端點 / Endpoints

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

## 輸入輸出 / Input & output

單位嚴格區分：CTSI的tp_ug_l為µg/L，classify的tp_mg_l為mg/L（batch未給tp_mg_l時以tp_ug_l/1000換算）。網頁批次CSV表頭：name,do,bod,ss,nh3,sd,chla,tp_ug,ph,tp_mg。錯誤回400 JSON。

## 錯誤處理 / Errors

參數不合法時回 4xx 與 JSON 錯誤訊息（部分端點為中英雙語）；上游資料抓取失敗時，具快取的端點回舊快取並標示 `stale`，無快取時回 502 類錯誤。Agent 應把錯誤原文與狀態碼回報使用者，不要以猜測值替代。On error, report the status code and message verbatim; do not substitute guessed values.

## 限制與安全 / Limitations & safety

- 計算僅供參考，不取代官方監測判定；不連即時監測資料，輸入由使用者提供。
- 分類只判定有輸入且該類有數值基準者；戊類SS為定性標準不做數值判定；大腸桿菌（統計評定）與附表二健康基準未納入。

- 僅綁127.0.0.1、免金鑰、無外部請求。Agent須核對單位（µg/L vs mg/L）再送出，並註明結果為參考分級。
- 金鑰/token 不得寫入 repo 或文件；範例一律佔位符。Never write keys/tokens into the repo or docs.
