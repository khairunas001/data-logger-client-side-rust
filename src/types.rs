use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LogEntry {
    pub id: i64,
    pub tanggal: String,
    pub waktu: String,
    pub suhu: f64,
    pub sv: f64,
}
