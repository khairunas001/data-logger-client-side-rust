use web_sys::Element;

use crate::dom::{append, by_id, clear, document, el};
use crate::timezone;
use crate::types::LogEntry;

pub fn render_table(container_id: &str, loggers: &[LogEntry]) {
    let doc = document();
    let container = by_id(container_id);
    clear(&container);
    let zone = timezone::selected_zone();

    let table = el(&doc, "table", Some("center-table"), None);
    let thead = el(&doc, "thead", None, None);
    let head_row = el(&doc, "tr", None, None);
    for title in ["Date", "Time", "Process Value", "Set Value"] {
        append(&head_row, &el(&doc, "th", None, Some(title)));
    }
    append(&thead, &head_row);
    append(&table, &thead);

    let tbody = el(&doc, "tbody", None, None);
    if loggers.is_empty() {
        let row = el(&doc, "tr", None, None);
        let cell = el(&doc, "td", None, Some("No readings available"));
        cell.set_attribute("colspan", "4").ok();
        append(&row, &cell);
        append(&tbody, &row);
    } else {
        for entry in loggers {
            let local = timezone::format_entry(entry, &zone);
            let row = el(&doc, "tr", None, None);
            append(&row, &el(&doc, "td", None, Some(&local.date)));
            append(
                &row,
                &el(
                    &doc,
                    "td",
                    None,
                    Some(&format!("{} {}", local.time, local.offset)),
                ),
            );
            append(
                &row,
                &el(&doc, "td", None, Some(&format!("{} °C", entry.suhu))),
            );
            append(
                &row,
                &el(&doc, "td", None, Some(&format!("{} °C", entry.sv))),
            );
            append(&tbody, &row);
        }
    }
    append(&table, &tbody);
    append(&container, &table);
}

pub fn render_result_table(container: &Element, logs: &[LogEntry]) {
    let doc = document();
    let zone = timezone::selected_zone();
    let table = el(&doc, "table", Some("center-table"), None);
    let thead = el(&doc, "thead", None, None);
    let head_row = el(&doc, "tr", None, None);
    for title in ["ID", "Date", "Time", "Temperature", "Set Value"] {
        append(&head_row, &el(&doc, "th", None, Some(title)));
    }
    append(&thead, &head_row);
    append(&table, &thead);

    let tbody = el(&doc, "tbody", None, None);
    for entry in logs {
        let local = timezone::format_entry(entry, &zone);
        let row = el(&doc, "tr", None, None);
        let values = [
            entry.id.to_string(),
            local.date,
            format!("{} {}", local.time, local.offset),
            entry.suhu.to_string(),
            entry.sv.to_string(),
        ];
        for value in values {
            append(&row, &el(&doc, "td", None, Some(&value)));
        }
        append(&tbody, &row);
    }
    append(&table, &tbody);
    clear(container);
    append(container, &table);
}
