use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlSelectElement, Storage};

use crate::dom::by_id;
use crate::types::LogEntry;

const STORAGE_KEY: &str = "datalogger_timezone";
const AUTO_VALUE: &str = "auto";

#[wasm_bindgen(inline_js = r#"
const formatterCache = new Map();

function formatterFor(timeZone) {
  let formatter = formatterCache.get(timeZone);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat("en-GB", {
      timeZone,
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
      hourCycle: "h23",
      timeZoneName: "shortOffset"
    });
    formatterCache.set(timeZone, formatter);
  }
  return formatter;
}

function partsFor(ms, timeZone) {
  const parts = {};
  for (const part of formatterFor(timeZone).formatToParts(new Date(ms))) {
    parts[part.type] = part.value;
  }
  if (parts.hour === "24") parts.hour = "00";
  return parts;
}

export function browserTimeZone() {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC";
  } catch (_) {
    return "UTC";
  }
}

export function supportedTimeZones() {
  let zones = [];
  try {
    if (typeof Intl.supportedValuesOf === "function") {
      zones = Intl.supportedValuesOf("timeZone");
    }
  } catch (_) {}
  if (!zones.length) {
    zones = ["Asia/Jakarta", "Asia/Makassar", "Asia/Jayapura", "Asia/Singapore", "Asia/Tokyo", "Europe/London", "America/New_York"];
  }
  const result = ["UTC"];
  for (const zone of zones) {
    if (zone !== "UTC") result.push(zone);
  }
  return result;
}

export function formatInTimeZone(ms, timeZone) {
  try {
    const parts = partsFor(ms, timeZone);
    let offset = parts.timeZoneName || "UTC";
    offset = offset.replace("GMT", "UTC").replace(/^UTC[+-]0$/, "UTC");
    return [
      `${parts.year}-${parts.month}-${parts.day}`,
      `${parts.hour}:${parts.minute}:${parts.second}`,
      offset
    ];
  } catch (_) {
    const date = new Date(ms);
    const pad = (value) => String(value).padStart(2, "0");
    return [
      `${date.getUTCFullYear()}-${pad(date.getUTCMonth() + 1)}-${pad(date.getUTCDate())}`,
      `${pad(date.getUTCHours())}:${pad(date.getUTCMinutes())}:${pad(date.getUTCSeconds())}`,
      "UTC"
    ];
  }
}

export function zonedDateTimeToUtcMs(dateStr, timeStr, timeZone) {
  const [year, month, day] = dateStr.split("-").map(Number);
  const [hour, minute, second = 0] = timeStr.split(":").map(Number);
  const desired = Date.UTC(year, month - 1, day, hour, minute, second);
  let timestamp = desired;
  for (let i = 0; i < 2; i++) {
    const parts = partsFor(timestamp, timeZone);
    const observed = Date.UTC(
      Number(parts.year),
      Number(parts.month) - 1,
      Number(parts.day),
      Number(parts.hour),
      Number(parts.minute),
      Number(parts.second)
    );
    timestamp += desired - observed;
  }
  return timestamp;
}
"#)]
extern "C" {
    #[wasm_bindgen(js_name = browserTimeZone)]
    fn browser_time_zone() -> String;

    #[wasm_bindgen(js_name = supportedTimeZones)]
    fn supported_time_zones() -> js_sys::Array;

    #[wasm_bindgen(js_name = formatInTimeZone)]
    fn format_in_time_zone(ms: f64, time_zone: &str) -> js_sys::Array;

    #[wasm_bindgen(js_name = zonedDateTimeToUtcMs)]
    fn zoned_date_time_to_utc_ms(date: &str, time: &str, time_zone: &str) -> f64;
}

pub struct TimeParts {
    pub date: String,
    pub time: String,
    pub offset: String,
}

fn storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn browser_zone() -> String {
    let zone = browser_time_zone();
    if zone.is_empty() {
        "UTC".to_string()
    } else {
        zone
    }
}

pub fn selected_selection() -> String {
    storage()
        .and_then(|storage| storage.get_item(STORAGE_KEY).ok())
        .flatten()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| AUTO_VALUE.to_string())
}

fn zone_for_selection(selection: &str) -> String {
    if selection == AUTO_VALUE {
        browser_zone()
    } else {
        selection.to_string()
    }
}

pub fn selected_zone() -> String {
    zone_for_selection(&selected_selection())
}

pub fn save_selection(selection: &str) {
    if let Some(storage) = storage() {
        let value = if selection.is_empty() {
            AUTO_VALUE
        } else {
            selection
        };
        let _ = storage.set_item(STORAGE_KEY, value);
    }
}

pub fn select_value() -> String {
    by_id("timezone-select")
        .dyn_into::<HtmlSelectElement>()
        .map(|select| select.value())
        .unwrap_or_else(|_| AUTO_VALUE.to_string())
}

pub fn init_select() {
    let select = by_id("timezone-select")
        .dyn_into::<HtmlSelectElement>()
        .expect("timezone select not found");
    let doc = crate::dom::document();
    select.set_inner_html("");

    let mut options: Vec<(String, String)> = vec![
        (
            AUTO_VALUE.to_string(),
            format!("Auto ({})", browser_zone()),
        ),
        ("UTC".to_string(), "UTC".to_string()),
    ];

    let zones = supported_time_zones();
    for index in 0..zones.length() {
        if let Some(zone) = zones.get(index).as_string() {
            if zone != "UTC" {
                options.push((zone.clone(), zone));
            }
        }
    }

    for (value, label) in options {
        let option = doc.create_element("option").expect("failed to create option");
        option.set_attribute("value", &value).ok();
        option.set_text_content(Some(&label));
        select.append_child(&option).ok();
    }

    let stored = selected_selection();
    select.set_value(&stored);
    if select.value().is_empty() {
        select.set_value(AUTO_VALUE);
        save_selection(AUTO_VALUE);
    }
}

pub fn format_ms(ms: f64, zone: &str) -> TimeParts {
    let values = format_in_time_zone(ms, zone);
    let get = |index: u32| values.get(index).as_string().unwrap_or_default();
    TimeParts {
        date: get(0),
        time: get(1),
        offset: get(2),
    }
}

pub fn format_entry(entry: &LogEntry, zone: &str) -> TimeParts {
    match entry.timestamp_ms() {
        Some(ms) => format_ms(ms, zone),
        None => TimeParts {
            date: entry.tanggal.clone(),
            time: entry.waktu.clone(),
            offset: "UTC".to_string(),
        },
    }
}

pub fn local_datetime_to_utc_ms(date: &str, time: &str, zone: &str) -> Option<f64> {
    let ms = zoned_date_time_to_utc_ms(date, time, zone);
    if ms.is_finite() {
        Some(ms)
    } else {
        None
    }
}

pub fn ms_to_iso_utc(ms: f64) -> String {
    js_sys::Date::new(&JsValue::from_f64(ms))
        .to_iso_string()
        .as_string()
        .unwrap_or_default()
}
