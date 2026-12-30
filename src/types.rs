use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LogEntry {
    pub id: i64,
    #[serde(default)]
    pub tanggal: String,
    #[serde(default)]
    pub waktu: String,
    pub suhu: f64,
    pub sv: f64,
    #[serde(default)]
    pub recorded_at: String,
}

impl LogEntry {
    pub fn timestamp_ms(&self) -> Option<f64> {
        if !self.recorded_at.is_empty() {
            let ms = js_sys::Date::parse(&self.recorded_at);
            if ms.is_finite() {
                return Some(ms);
            }
        }
        if !self.tanggal.is_empty() && !self.waktu.is_empty() {
            let fallback = format!("{}T{}Z", self.tanggal, self.waktu);
            let ms = js_sys::Date::parse(&fallback);
            if ms.is_finite() {
                return Some(ms);
            }
        }
        None
    }
}
