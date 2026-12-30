use crate::dom::{by_id, set_text};
use crate::timezone;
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
    let zone = timezone::selected_zone();
    let parts = timezone::format_ms(js_sys::Date::now(), &zone);

    let date_display = if parts.date.len() == 10 {
        format!(
            "{}/{}/{}",
            &parts.date[8..10],
            &parts.date[5..7],
            &parts.date[0..4]
        )
    } else {
        parts.date.clone()
    };

    set_text(&by_id("clock-time"), &parts.time);
    set_text(&by_id("clock-date"), &date_display);
    if let Some(label) = crate::dom::document().get_element_by_id("clock-label") {
        set_text(&label, &format!("Current Time ({})", parts.offset));
    }
}
