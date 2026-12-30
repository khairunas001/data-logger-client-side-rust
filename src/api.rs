use gloo_net::http::Request;
use serde::Deserialize;

use crate::types::LogEntry;

const API_BASE: &str = "/api";

#[derive(Deserialize)]
struct ApiResponse {
    data: Option<Vec<LogEntry>>,
}

async fn fetch_entries(path: &str) -> Result<Vec<LogEntry>, String> {
    let response = Request::get(&format!("{API_BASE}{path}"))
        .send()
        .await
        .map_err(|err| format!("request error: {err}"))?;

    let status = response.status();
    if status == 404 {
        return Ok(Vec::new());
    }
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}"));
    }

    let body = response
        .text()
        .await
        .map_err(|err| format!("body error: {err}"))?;
    let parsed: ApiResponse =
        serde_json::from_str(&body).map_err(|err| format!("json error: {err}"))?;
    Ok(parsed.data.unwrap_or_default())
}

pub async fn fetch_logs() -> Result<Vec<LogEntry>, String> {
    fetch_entries("/loggers").await
}

pub async fn fetch_current() -> Result<Option<LogEntry>, String> {
    Ok(fetch_entries("/loggers/currentvalue")
        .await?
        .into_iter()
        .next())
}

pub async fn fetch_range(
    tanggal: &str,
    waktu_awal: &str,
    waktu_akhir: &str,
) -> Result<Vec<LogEntry>, String> {
    let path = format!(
        "/loggers/logs-by-date-and-time-range?tanggal={}&waktu_awal={}&waktu_akhir={}",
        encode(tanggal),
        encode(waktu_awal),
        encode(waktu_akhir)
    );
    fetch_entries(&path).await
}

fn encode(value: &str) -> String {
    js_sys::encode_uri_component(value)
        .as_string()
        .unwrap_or_else(|| value.to_string())
}
