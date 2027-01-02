# Taiwan Water Quality — RPI/CTSI scores in seconds

> **Pain point:** Water-quality indices are tedious to compute by hand. This calculator applies MOENV standards for RPI and CTSI instantly.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-water-quality && cd taiwan-water-quality && cargo run --release → http://127.0.0.1:8903`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣水質指標 RPI / CTSI 計算 Taiwan Water Quality RPI/CTSI Calculator

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-axum-orange.svg)](https://www.rust-lang.org/)
[![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-water-quality)](https://github.com/thorughbred78ai-svg/taiwan-water-quality/releases)

![Screenshot](docs/screenshot.png)

繁體中文 | [English](#english)

依台灣環境部公開標準計算河川污染指數（RPI）、水庫卡爾森優養指數（CTSI），並對照地面水體分類（甲～戊類）。Rust axum 單一服務、雙語介面（繁中／English）、批次 CSV 匯入、圖表與分級徽章。計算結果僅供參考，不取代官方監測判定。

## 功能

- **河川污染指數 RPI**：溶氧量 DO、生化需氧量 BOD5、懸浮固體 SS、氨氮 NH3-N 四項積分（1/3/6/10 點），判定未（稍）受／輕度／中度／嚴重污染。
- **水庫卡爾森指數 CTSI**：透明度 SD、葉綠素 a、總磷 TP 換算 TSI 後平均，判定貧養／普養／優養，含單一參數判定。
- **地面水體分類對照**：pH、DO、BOD、SS、NH3-N、TP 對照甲～戊類基準，逐類逐項符合判定與最佳符合分類（超戊類提示）。
- **批次 CSV**：上傳或貼上 CSV 一次計算多測站 RPI/CTSI/分類，結果表格、長條圖與 CSV 下載。
- 範例資料、雙語切換、REST API。

## 一行啟動

```bash
cargo run --release   # http://127.0.0.1:8903
```

或下載 Release binary 後直接執行（`PORT` 環境變數可改埠號；`IDLE_TIMEOUT_SECS=0` 停用閒置自動結束，預設 600 秒）。systemd socket activation 範例在 `systemd/`（127.0.0.1:8903，閒置 600 秒自動結束，含 mimalloc 調校）。

## API

```bash
curl -X POST localhost:8903/api/rpi -H 'Content-Type: application/json' \
  -d '{"do_mg_l":5.2,"bod5_mg_l":3.8,"ss_mg_l":35,"nh3n_mg_l":0.8}'
curl -X POST localhost:8903/api/ctsi -H 'Content-Type: application/json' \
  -d '{"sd_m":1.8,"chla_ug_l":12,"tp_ug_l":35}'
curl -X POST localhost:8903/api/classify -H 'Content-Type: application/json' \
  -d '{"ph":7.4,"do_mg_l":5.8,"bod5_mg_l":1.6,"ss_mg_l":18,"nh3n_mg_l":0.22,"tp_mg_l":0.04}'
# 批次：POST /api/batch {"rows":[{name,do_mg_l,bod5_mg_l,ss_mg_l,nh3n_mg_l,sd_m,chla_ug_l,tp_ug_l,ph,tp_mg_l}, ...]}
```

CSV 格式（首列標題，缺值留空）：`name,do,bod,ss,nh3,sd,chla,tp_ug,ph,tp_mg`（tp_ug 為 µg/L、tp_mg 為 mg/L）。

## 標準出處

- RPI、CTSI：環境部全國環境水質監測資訊網（wq.moenv.gov.tw）「河川污染指數」「卡爾森指數」；RPI 依 2013-05-30 環署水字第 1020045468 號函研商結論修訂基準。CTSI 公式：TSI(SD)=60−14.41·ln(SD[m])、TSI(Chl-a)=9.81·ln(Chl-a[µg/L])+30.6、TSI(TP)=14.42·ln(TP[µg/L])+4.15，CTSI 為三者平均；<40 貧養、40–50 普養、>50 優養。
- 地面水體分類：「地面水體分類及水質標準」附表一陸域地面水體（河川、湖泊）保護生活環境相關環境基準（2017-09-13 環署水字第 1060071140 號令修正）。

## 限制

- 分類對照只判定有輸入且該類有數值基準的項目；戊類 SS 為定性標準（無漂浮物且無油污），不做數值判定。
- 大腸桿菌採統計評定（P95／中位數，2026 年修正），未納入單筆判定；保護人體健康基準（附表二，重金屬等）未納入。
- RPI 表格界值以檢測報告位數表示，程式以連續門檻判定落在印刷界值之間的數值。
- 本工具不連接即時監測資料，輸入值由使用者提供。

## 授權

MIT License，創作者 HHHuang。

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/rpi`、`/ctsi`、`/classify` 指令查詢、`/status` 狀態查詢與訂閱變更推播（snapshot 去重）。token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

---

## English

Computes Taiwan's River Pollution Index (RPI) and reservoir Carlson Trophic State Index (CTSI), and checks surface-water classification (Class A-E), from Taiwan Ministry of Environment public standards. A single Rust axum service with a bilingual UI (Traditional Chinese / English), batch CSV import, charts, and level badges. Results are for reference only and do not replace official assessment.

### Features

- **RPI**: point scores (1/3/6/10) for DO, BOD5, SS, and NH3-N; non/slightly, lightly, moderately, or severely polluted.
- **CTSI**: transparency (SD), chlorophyll-a, and total phosphorus converted to TSI and averaged; oligotrophic / mesotrophic / eutrophic, with single-parameter classes.
- **Classification**: pH, DO, BOD, SS, NH3-N, TP checked against Class A-E criteria item by item, with the best class met (or beyond Class E).
- **Batch CSV**: paste or upload CSV for many stations at once; results table, bar chart, and CSV download.
- Sample data, language toggle, REST API (`POST /api/rpi`, `/api/ctsi`, `/api/classify`, `/api/batch`).

### Quick start

```bash
cargo run --release   # http://127.0.0.1:8903
```

Or run the Release binary directly (`PORT` overrides the port; `IDLE_TIMEOUT_SECS=0` disables the 600-second idle exit). systemd socket-activation examples are in `systemd/` (127.0.0.1:8903, mimalloc tuning included).

### Sources and limits

- RPI/CTSI: Ministry of Environment, National Environmental Water Quality Monitoring Information Network (wq.moenv.gov.tw); RPI per the 2013-05-30 revision. CTSI = mean of TSI(SD)=60-14.41 ln(SD[m]), TSI(Chl-a)=9.81 ln(Chl-a[ug/L])+30.6, TSI(TP)=14.42 ln(TP[ug/L])+4.15.
- Classification: Appendix 1 (land surface waters) of the Surface Water Body Classification and Water Quality Standards (2017-09-13 amendment).
- Only provided parameters with a numeric standard for that class are assessed; Class E SS is qualitative. E. coli (statistical P95/median assessment) and human-health criteria (Appendix 2) are excluded. No live monitoring data is fetched.

### License

MIT License, creator HHHuang.

## Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/rpi`, `/ctsi`, `/classify` queries, `/status`, plus subscription change pushes (snapshot de-duplication). Token via environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

<!-- related-projects -->
## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）


## AI Agent / Skill / MCP

AI Agent 使用說明見 [SKILL.md](SKILL.md)（用途、觸發時機、端點表、curl 範例、限制與安全）；完整 API 說明見 [docs/API.md](docs/API.md)；MCP 調用方式（本 repo 未內建 MCP server，以 HTTP 呼叫或通用 wrapper 映射）見 [mcp/README.md](mcp/README.md)。服務本機位址 `http://127.0.0.1:8903`，呼叫前先 `curl http://127.0.0.1:8903/health`。

For AI agents: see [SKILL.md](SKILL.md), [docs/API.md](docs/API.md), and [mcp/README.md](mcp/README.md) (no built-in MCP server; call the local HTTP API at `http://127.0.0.1:8903` or map it with a generic wrapper).

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：核心計算與內嵌資料皆在本機執行，不抓取上游即時資料，斷網可正常使用；結果僅依使用者輸入與內嵌參數，仍須專業覆核。
- English: Core computation and embedded data run locally with no upstream realtime fetch, so it works offline; results depend only on user input and embedded parameters and still need professional review.

## Batch A flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖台，PMTiles 不適用，明示 cannot_judge。
- 離線行為：本機服務（127.0.0.1:8903）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png 存在，但為改版前擷取、本批未重拍，日夜主題外觀以實機為準（缺口如實）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。


Dual-licensed under MIT OR Apache-2.0; see `LICENSE` and `LICENSE-APACHE`. 本專案採 MIT OR Apache-2.0 雙授權。
