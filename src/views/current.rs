use wasm_bindgen::JsValue;

use crate::dom::{by_id, set_text};
use crate::types::LogEntry;

pub fn render_current(entry: Option<&LogEntry>) {
    let pv = by_id("pv-box");
    let sv = by_id("sv-box");

    match entry {
        Some(entry) => {
            set_text(&pv, &format!("{}°C", entry.suhu));
            set_text(&sv, &format!("{}°C", entry.sv));
            if entry.suhu > entry.sv {
                pv.set_attribute("class", "status-value is-alert").ok();
            } else {
                pv.set_attribute("class", "status-value").ok();
            }
        }
        None => {
            set_text(&pv, "--");
            set_text(&sv, "--");
            pv.set_attribute("class", "status-value").ok();
        }
    }
}

pub fn render_clock() {
    // WIB selalu UTC+7, tanpa DST.
    let wib_ms = js_sys::Date::now() + 7.0 * 3_600_000.0;
    let now = js_sys::Date::new(&JsValue::from_f64(wib_ms));

    let time = format!(
        "{:02}:{:02}:{:02}",
        now.get_utc_hours(),
        now.get_utc_minutes(),
        now.get_utc_seconds()
    );
    let date = format!(
        "{:02}/{:02}/{}",
        now.get_utc_date(),
        now.get_utc_month() + 1,
        now.get_utc_full_year()
    );

    set_text(&by_id("clock-time"), &time);
    set_text(&by_id("clock-date"), &date);
}
