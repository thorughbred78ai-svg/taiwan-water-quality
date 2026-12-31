//! Taiwan Water Quality RPI/CTSI Calculator 台灣水質指標計算
//! Standards 標準出處:
//! - RPI / CTSI: Ministry of Environment (Taiwan), National Environmental Water Quality
//!   Monitoring Information Network 環境部全國環境水質監測資訊網 (wq.moenv.gov.tw)
//!   RPI revised per 2013-05-30 meeting (環署水字第1020045468號函).
//! - Surface water classification: 地面水體分類及水質標準 Appendix 1 (附表一,
//!   保護生活環境相關環境基準, 陸域地面水體), 2017-09-13 amendment
//!   環署水字第1060071140號令. E. coli is assessed statistically (P95/median)
//!   under the 2026 amendment and is therefore not single-sample classified here.
use axum::{extract::Request, http::StatusCode, middleware::{self, Next},
    response::{Html, IntoResponse, Json}, routing::{get, post}, Router};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

const INDEX: &str = include_str!("index.html");
fn err(msg: &str) -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": msg})))
}
fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }

// ---------- RPI 河川污染指數 ----------
// Points 點數: 1 / 3 / 6 / 10. Table bounds assume reported decimal places;
// continuous thresholds are used so values between printed bounds still classify.
fn rpi_points_do(v: f64) -> u32 { if v >= 6.5 {1} else if v > 4.5 {3} else if v >= 2.0 {6} else {10} }
fn rpi_points_bod(v: f64) -> u32 { if v <= 3.0 {1} else if v < 5.0 {3} else if v <= 15.0 {6} else {10} }
fn rpi_points_ss(v: f64) -> u32 { if v <= 20.0 {1} else if v < 50.0 {3} else if v <= 100.0 {6} else {10} }
fn rpi_points_nh3(v: f64) -> u32 { if v <= 0.50 {1} else if v < 1.00 {3} else if v <= 3.00 {6} else {10} }
fn rpi_level(s: f64) -> &'static str {
    if s <= 2.0 {"non_or_slightly_polluted"} else if s <= 3.0 {"lightly_polluted"}
    else if s <= 6.0 {"moderately_polluted"} else {"severely_polluted"}
}
#[derive(Deserialize)]
struct RpiIn { do_mg_l: f64, bod5_mg_l: f64, ss_mg_l: f64, nh3n_mg_l: f64 }
#[derive(Serialize)]
struct RpiOut { rpi: f64, level: &'static str,
    points: serde_json::Value, inputs: serde_json::Value }
fn calc_rpi(i: &RpiIn) -> Result<RpiOut, &'static str> {
    if [i.do_mg_l, i.bod5_mg_l, i.ss_mg_l, i.nh3n_mg_l].iter().any(|v| !v.is_finite() || *v < 0.0) {
        return Err("all RPI inputs must be finite numbers >= 0");
    }
    let p = [rpi_points_do(i.do_mg_l), rpi_points_bod(i.bod5_mg_l),
             rpi_points_ss(i.ss_mg_l), rpi_points_nh3(i.nh3n_mg_l)];
    let s = p.iter().sum::<u32>() as f64 / 4.0;
    Ok(RpiOut { rpi: round2(s), level: rpi_level(s),
        points: serde_json::json!({"do":p[0],"bod5":p[1],"ss":p[2],"nh3n":p[3]}),
        inputs: serde_json::json!({"do_mg_l":i.do_mg_l,"bod5_mg_l":i.bod5_mg_l,"ss_mg_l":i.ss_mg_l,"nh3n_mg_l":i.nh3n_mg_l}) })
}
async fn api_rpi(Json(i): Json<RpiIn>) -> impl IntoResponse {
    match calc_rpi(&i) { Ok(o) => Json(serde_json::to_value(o).unwrap()).into_response(),
                         Err(e) => err(e).into_response() }
}

// ---------- CTSI 卡爾森指數 ----------
// TSI(SD)=60-14.41 ln(SD[m]); TSI(Chl-a)=9.81 ln(Chl-a[ug/L])+30.6;
// TSI(TP)=14.42 ln(TP[ug/L])+4.15; CTSI = mean of the three.
fn ctsi_level(v: f64) -> &'static str {
    if v < 40.0 {"oligotrophic"} else if v <= 50.0 {"mesotrophic"} else {"eutrophic"}
}
#[derive(Deserialize)]
struct CtsiIn { sd_m: f64, chla_ug_l: f64, tp_ug_l: f64 }
#[derive(Serialize)]
struct CtsiOut { ctsi: f64, level: &'static str, tsi: serde_json::Value,
    single_parameter: serde_json::Value, inputs: serde_json::Value }
fn calc_ctsi(i: &CtsiIn) -> Result<CtsiOut, &'static str> {
    if [i.sd_m, i.chla_ug_l, i.tp_ug_l].iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err("all CTSI inputs must be finite numbers > 0");
    }
    let sd = 60.0 - 14.41 * i.sd_m.ln();
    let ch = 9.81 * i.chla_ug_l.ln() + 30.6;
    let tp = 14.42 * i.tp_ug_l.ln() + 4.15;
    let c = (sd + ch + tp) / 3.0;
    // Single-parameter eutrophication classes 單一參數優養判定
    let sp_sd = if i.sd_m > 4.0 {"oligotrophic"} else if i.sd_m >= 2.0 {"mesotrophic"} else {"eutrophic"};
    let sp_ch = if i.chla_ug_l < 2.6 {"oligotrophic"} else if i.chla_ug_l <= 7.2 {"mesotrophic"} else {"eutrophic"};
    let sp_tp = if i.tp_ug_l < 12.0 {"oligotrophic"} else if i.tp_ug_l <= 24.0 {"mesotrophic"} else {"eutrophic"};
    Ok(CtsiOut { ctsi: round2(c), level: ctsi_level(c),
        tsi: serde_json::json!({"sd":round2(sd),"chla":round2(ch),"tp":round2(tp)}),
        single_parameter: serde_json::json!({"sd":sp_sd,"chla":sp_ch,"tp":sp_tp}),
        inputs: serde_json::json!({"sd_m":i.sd_m,"chla_ug_l":i.chla_ug_l,"tp_ug_l":i.tp_ug_l}) })
}
async fn api_ctsi(Json(i): Json<CtsiIn>) -> impl IntoResponse {
    match calc_ctsi(&i) { Ok(o) => Json(serde_json::to_value(o).unwrap()).into_response(),
                          Err(e) => err(e).into_response() }
}

// ---------- Surface-water classification 地面水體分類 (附表一 陸域) ----------
struct ClassStd { code: &'static str, ph: (f64, f64), do_min: f64, bod_max: f64,
    ss_max: Option<f64>, nh3_max: Option<f64>, tp_max: Option<f64> }
const CLASSES: [ClassStd; 5] = [
    ClassStd { code:"A", ph:(6.5,8.5), do_min:6.5, bod_max:1.0,  ss_max:Some(25.0),  nh3_max:Some(0.1), tp_max:Some(0.02) },
    ClassStd { code:"B", ph:(6.5,9.0), do_min:5.5, bod_max:2.0,  ss_max:Some(25.0),  nh3_max:Some(0.3), tp_max:Some(0.05) },
    ClassStd { code:"C", ph:(6.5,9.0), do_min:4.5, bod_max:4.0,  ss_max:Some(40.0),  nh3_max:Some(0.3), tp_max:None },
    ClassStd { code:"D", ph:(6.0,9.0), do_min:3.0, bod_max:8.0,  ss_max:Some(100.0), nh3_max:None,      tp_max:None },
    // Class E SS standard is qualitative (no floating matter / oil), not numeric.
    ClassStd { code:"E", ph:(6.0,9.0), do_min:2.0, bod_max:10.0, ss_max:None,        nh3_max:None,      tp_max:None },
];
#[derive(Deserialize, Default)]
struct ClassifyIn { ph: Option<f64>, do_mg_l: Option<f64>, bod5_mg_l: Option<f64>,
    ss_mg_l: Option<f64>, nh3n_mg_l: Option<f64>, tp_mg_l: Option<f64> }
fn check(opt: Option<f64>, pass: impl Fn(f64) -> bool) -> Option<bool> { opt.map(pass) }
fn calc_classify(i: &ClassifyIn) -> Result<serde_json::Value, &'static str> {
    let vals = [i.ph, i.do_mg_l, i.bod5_mg_l, i.ss_mg_l, i.nh3n_mg_l, i.tp_mg_l];
    if vals.iter().all(|v| v.is_none()) { return Err("provide at least one parameter"); }
    if vals.iter().flatten().any(|v| !v.is_finite() || *v < 0.0) {
        return Err("all inputs must be finite numbers >= 0");
    }
    if let Some(ph) = i.ph { if ph > 14.0 { return Err("pH must be <= 14"); } }
    let mut rows = Vec::new(); let mut best: Option<&str> = None;
    for c in &CLASSES {
        let items = serde_json::json!({
            "ph":   check(i.ph, |v| v >= c.ph.0 && v <= c.ph.1),
            "do":   check(i.do_mg_l, |v| v >= c.do_min),
            "bod5": check(i.bod5_mg_l, |v| v <= c.bod_max),
            "ss":   match (i.ss_mg_l, c.ss_max) { (Some(v), Some(m)) => Some(v <= m), _ => None },
            "nh3n": match (i.nh3n_mg_l, c.nh3_max) { (Some(v), Some(m)) => Some(v <= m), _ => None },
            "tp":   match (i.tp_mg_l, c.tp_max) { (Some(v), Some(m)) => Some(v <= m), _ => None },
        });
        let assessed: Vec<bool> = items.as_object().unwrap().values()
            .filter_map(|v| v.as_bool()).collect();
        let pass = !assessed.is_empty() && assessed.iter().all(|b| *b);
        if pass && best.is_none() { best = Some(c.code); }
        rows.push(serde_json::json!({"class": c.code, "pass": pass, "items": items}));
    }
    Ok(serde_json::json!({
        "best_class": best,               // null = beyond Class E 超戊類
        "beyond_class_e": best.is_none(),
        "classes": rows,
        "note": "Only provided parameters with a numeric standard for that class are assessed; Class E SS is qualitative (no floating matter/oil). E. coli excluded (statistical P95/median assessment)."
    }))
}
async fn api_classify(Json(i): Json<ClassifyIn>) -> impl IntoResponse {
    match calc_classify(&i) { Ok(o) => Json(o).into_response(), Err(e) => err(e).into_response() }
}

// ---------- Batch 批次 ----------
#[derive(Deserialize)]
struct BatchRow { name: String, do_mg_l: Option<f64>, bod5_mg_l: Option<f64>,
    ss_mg_l: Option<f64>, nh3n_mg_l: Option<f64>, sd_m: Option<f64>,
    chla_ug_l: Option<f64>, tp_ug_l: Option<f64>, ph: Option<f64>, tp_mg_l: Option<f64> }
#[derive(Deserialize)]
struct BatchIn { rows: Vec<BatchRow> }
async fn api_batch(Json(i): Json<BatchIn>) -> impl IntoResponse {
    if i.rows.len() > 1000 { return err("at most 1000 rows").into_response(); }
    let out: Vec<serde_json::Value> = i.rows.iter().map(|r| {
        let rpi = match (r.do_mg_l, r.bod5_mg_l, r.ss_mg_l, r.nh3n_mg_l) {
            (Some(a), Some(b), Some(c), Some(d)) =>
                calc_rpi(&RpiIn{do_mg_l:a,bod5_mg_l:b,ss_mg_l:c,nh3n_mg_l:d}).ok()
                    .map(|o| serde_json::to_value(o).unwrap()),
            _ => None };
        let ctsi = match (r.sd_m, r.chla_ug_l, r.tp_ug_l) {
            (Some(a), Some(b), Some(c)) =>
                calc_ctsi(&CtsiIn{sd_m:a,chla_ug_l:b,tp_ug_l:c}).ok()
                    .map(|o| serde_json::to_value(o).unwrap()),
            _ => None };
        let classify = calc_classify(&ClassifyIn{ ph:r.ph, do_mg_l:r.do_mg_l,
            bod5_mg_l:r.bod5_mg_l, ss_mg_l:r.ss_mg_l, nh3n_mg_l:r.nh3n_mg_l,
            tp_mg_l: r.tp_mg_l.or_else(|| r.tp_ug_l.map(|v| v/1000.0)) }).ok();
        serde_json::json!({"name": r.name, "rpi": rpi, "ctsi": ctsi, "classify": classify})
    }).collect();
    Json(serde_json::json!({"results": out})).into_response()
}


// ---- Batch A flagship parity: local AI gate + evidence labelling ----
// Start/stop toggles only this service's AI gate (shared Ollama untouched).
// Load/temperature: >=90C defers, >=85C downshifts (see ai_status.rs);
// unreadable load/temperature is cannot_judge, never "idle/safe".
mod ai_status;
static AI_GATE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(true);
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_status::status_json(
        AI_GATE.load(std::sync::atomic::Ordering::Relaxed)))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(true, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    AI_GATE.store(false, std::sync::atomic::Ordering::Relaxed);
    ai_status_h().await
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "schema": "tw-evidence-label/1",
        "evidence_classes": ["observed","satellite","model","registry",
                             "statistics","cannot_judge"],
        "pmtiles": "cannot_judge",
        "pmtiles_note_zh": "本套尚未整合 PMTiles 單檔圖磚，明示 cannot_judge，不假造；既有圖層/格式維持原狀",
        "pmtiles_note_en": "PMTiles single-file tiles are not integrated in this package yet: declared cannot_judge, never fabricated; existing layers/formats unchanged",
        "cannot_judge_note": "cannot_judge 不代表安全/良好；缺資料不臆測",
        "creator": "HHHuang", "license": "MIT"
    }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/api/ai/status", axum::routing::get(ai_status_h)).route("/api/ai/start", axum::routing::post(ai_start_h)).route("/api/ai/stop", axum::routing::post(ai_stop_h)).route("/api/evidence", axum::routing::get(evidence_h))
        .route("/", get(|| async { Html(INDEX) }))
        .route("/health", get(|| async { Json(serde_json::json!({"ok":true,"service":"taiwan-water-quality"})) }))
        .route("/api/rpi", post(api_rpi))
        .route("/api/ctsi", post(api_ctsi))
        .route("/api/classify", post(api_classify))
        .route("/api/batch", post(api_batch))
        ;
    let port: u16 = std::env::var("PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(8903);
    let addr = service_core::resolve_bind(std::env::var("BIND_ADDR").ok().as_deref(), None, port);
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    eprintln!("taiwan-water-quality listening on {addr}");
    let activity = std::sync::Arc::new(service_core::Activity::new());
    let idle_secs = service_core::idle_secs_from_env();
    let app = service_core::runtime::with_activity_tracking(app, activity.clone());
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))
        .await { eprintln!("error: server failed: {e }"); std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rpi_boundaries() {
        // DO: 6.5/4.6/4.5/2.0/1.9
        assert_eq!([6.5,4.6,4.5,2.0,1.9].map(rpi_points_do), [1,3,6,6,10]);
        // BOD5: 3.0/4.9/5.0/15.0/15.1
        assert_eq!([3.0,4.9,5.0,15.0,15.1].map(rpi_points_bod), [1,3,6,6,10]);
        // SS: 20/49.9/50/100/101
        assert_eq!([20.0,49.9,50.0,100.0,101.0].map(rpi_points_ss), [1,3,6,6,10]);
        // NH3-N: 0.50/0.99/1.00/3.00/3.01
        assert_eq!([0.50,0.99,1.00,3.00,3.01].map(rpi_points_nh3), [1,3,6,6,10]);
        // Level bounds S=2.0/3.0/6.0
        assert_eq!(rpi_level(2.0), "non_or_slightly_polluted");
        assert_eq!(rpi_level(2.25), "lightly_polluted");
        assert_eq!(rpi_level(3.0), "lightly_polluted");
        assert_eq!(rpi_level(3.25), "moderately_polluted");
        assert_eq!(rpi_level(6.0), "moderately_polluted");
        assert_eq!(rpi_level(6.25), "severely_polluted");
        let o = calc_rpi(&RpiIn{do_mg_l:7.0,bod5_mg_l:2.0,ss_mg_l:10.0,nh3n_mg_l:0.2}).unwrap();
        assert_eq!(o.rpi, 1.0);
        let o = calc_rpi(&RpiIn{do_mg_l:1.0,bod5_mg_l:20.0,ss_mg_l:200.0,nh3n_mg_l:5.0}).unwrap();
        assert_eq!((o.rpi, o.level), (10.0, "severely_polluted"));
        assert!(calc_rpi(&RpiIn{do_mg_l:-1.0,bod5_mg_l:2.0,ss_mg_l:10.0,nh3n_mg_l:0.2}).is_err());
    }
    #[test] fn ctsi_formula_and_levels() {
        // SD=1, Chl-a=1, TP=1 => TSI 60 / 30.6 / 4.15, mean 31.58
        let o = calc_ctsi(&CtsiIn{sd_m:1.0,chla_ug_l:1.0,tp_ug_l:1.0}).unwrap();
        assert_eq!(o.ctsi, 31.58); assert_eq!(o.level, "oligotrophic");
        assert_eq!(ctsi_level(39.99), "oligotrophic");
        assert_eq!(ctsi_level(40.0), "mesotrophic");
        assert_eq!(ctsi_level(50.0), "mesotrophic");
        assert_eq!(ctsi_level(50.01), "eutrophic");
        // Eutrophic example: SD 0.5m, Chl-a 30, TP 80
        let o = calc_ctsi(&CtsiIn{sd_m:0.5,chla_ug_l:30.0,tp_ug_l:80.0}).unwrap();
        assert_eq!(o.level, "eutrophic");
        assert_eq!(o.single_parameter["tp"], "eutrophic");
        // Single-parameter bounds: TP 12/24, Chl-a 2.6/7.2, SD 4/2
        let o = calc_ctsi(&CtsiIn{sd_m:4.0,chla_ug_l:2.6,tp_ug_l:12.0}).unwrap();
        assert_eq!(o.single_parameter["sd"], "mesotrophic");
        assert_eq!(o.single_parameter["chla"], "mesotrophic");
        assert_eq!(o.single_parameter["tp"], "mesotrophic");
        assert!(calc_ctsi(&CtsiIn{sd_m:0.0,chla_ug_l:1.0,tp_ug_l:1.0}).is_err());
    }
    #[test] fn classify_classes() {
        let a = calc_classify(&ClassifyIn{ph:Some(7.2),do_mg_l:Some(7.0),bod5_mg_l:Some(0.8),
            ss_mg_l:Some(10.0),nh3n_mg_l:Some(0.05),tp_mg_l:Some(0.01)}).unwrap();
        assert_eq!(a["best_class"], "A");
        // BOD 3 -> fails A/B, passes C
        let c = calc_classify(&ClassifyIn{ph:Some(7.0),do_mg_l:Some(5.0),bod5_mg_l:Some(3.0),
            ss_mg_l:Some(30.0),nh3n_mg_l:Some(0.2),tp_mg_l:Some(0.1)}).unwrap();
        assert_eq!(c["best_class"], "C");
        // DO 1.5 -> beyond E
        let x = calc_classify(&ClassifyIn{do_mg_l:Some(1.5),..Default::default()}).unwrap();
        assert_eq!(x["beyond_class_e"], true);
        // Boundary: DO exactly 6.5, BOD exactly 1 pass A
        let b = calc_classify(&ClassifyIn{do_mg_l:Some(6.5),bod5_mg_l:Some(1.0),..Default::default()}).unwrap();
        assert_eq!(b["best_class"], "A");
        assert!(calc_classify(&ClassifyIn::default()).is_err());
    }
}
