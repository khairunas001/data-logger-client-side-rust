use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, Event, HtmlInputElement, KeyboardEvent, Node, Storage};

use crate::dom::{append, by_id, clear, document, el, input_value};
use crate::types::LogEntry;

const STORAGE_KEY: &str = "datalogger_timezone";
const AUTO_VALUE: &str = "auto";
const MAX_RESULTS: usize = 80;

#[wasm_bindgen(inline_js = r#"
const formatterCache = new Map();
const offsetFormatterCache = new Map();

function fixedOffsetMinutes(timeZone) {
  const match = /^UTC([+-])(\d{2}):(\d{2})$/.exec(timeZone || "");
  if (!match) return null;
  const sign = match[1] === "-" ? -1 : 1;
  return sign * (Number(match[2]) * 60 + Number(match[3]));
}

function offsetLabel(minutes) {
  if (minutes === 0) return "UTC";
  const sign = minutes < 0 ? "-" : "+";
  const abs = Math.abs(minutes);
  const hours = Math.floor(abs / 60);
  const mins = abs % 60;
  return `UTC${sign}${hours}${mins ? ":" + String(mins).padStart(2, "0") : ""}`;
}

function normalizeOffsetName(name) {
  const value = String(name || "UTC").replace("GMT", "UTC");
  if (/^UTC[+-]0$/.test(value)) return "UTC";
  return value || "UTC";
}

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

function offsetFormatterFor(timeZone) {
  let formatter = offsetFormatterCache.get(timeZone);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat("en-GB", {
      timeZone,
      timeZoneName: "shortOffset"
    });
    offsetFormatterCache.set(timeZone, formatter);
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

export function scrollOptionIntoView(listId, index) {
  const list = document.getElementById(listId);
  if (!list) return;
  const options = list.querySelectorAll(".timezone-option");
  const option = options[index];
  if (!option) return;
  const listRect = list.getBoundingClientRect();
  const optionRect = option.getBoundingClientRect();
  if (optionRect.top < listRect.top) {
    list.scrollTop -= listRect.top - optionRect.top;
  } else if (optionRect.bottom > listRect.bottom) {
    list.scrollTop += optionRect.bottom - listRect.bottom;
  }
}

export function timeZoneOffsetLabel(ms, timeZone) {
  const fixed = fixedOffsetMinutes(timeZone);
  if (fixed !== null) return offsetLabel(fixed);
  try {
    const parts = offsetFormatterFor(timeZone).formatToParts(new Date(ms));
    let name = "UTC";
    for (const part of parts) {
      if (part.type === "timeZoneName") {
        name = part.value;
        break;
      }
    }
    return normalizeOffsetName(name);
  } catch (_) {
    return "UTC";
  }
}

export function formatInTimeZone(ms, timeZone) {
  const fixed = fixedOffsetMinutes(timeZone);
  if (fixed !== null) {
    const date = new Date(ms + fixed * 60000);
    const pad = (value) => String(value).padStart(2, "0");
    return [
      `${date.getUTCFullYear()}-${pad(date.getUTCMonth() + 1)}-${pad(date.getUTCDate())}`,
      `${pad(date.getUTCHours())}:${pad(date.getUTCMinutes())}:${pad(date.getUTCSeconds())}`,
      offsetLabel(fixed)
    ];
  }
  try {
    const parts = partsFor(ms, timeZone);
    const offset = normalizeOffsetName(parts.timeZoneName || "UTC");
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
  const fixed = fixedOffsetMinutes(timeZone);
  if (fixed !== null) return desired - fixed * 60000;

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

    #[wasm_bindgen(js_name = scrollOptionIntoView)]
    fn scroll_option_into_view(list_id: &str, index: u32);

    #[wasm_bindgen(js_name = timeZoneOffsetLabel)]
    fn time_zone_offset_label(ms: f64, time_zone: &str) -> String;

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

#[derive(Clone)]
struct TimeZoneOption {
    value: String,
    label: String,
    name: String,
    detail: String,
    name_search: String,
    value_search: String,
    offset_minutes: i32,
    is_auto: bool,
}

struct PickerState {
    options: Vec<TimeZoneOption>,
    selected: String,
    query: String,
    filtered: Vec<usize>,
    fixed: Option<TimeZoneOption>,
    active: Option<usize>,
    open: bool,
    truncated: bool,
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
    let value = input_value("timezone-select");
    if value.is_empty() {
        AUTO_VALUE.to_string()
    } else {
        value
    }
}

fn compact_name(value: &str) -> String {
    value
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_' && *c != '/' && *c != '-')
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn lower_no_spaces(value: &str) -> String {
    value
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn offset_short_label(minutes: i32) -> String {
    if minutes == 0 {
        return "UTC".to_string();
    }
    let sign = if minutes < 0 { "-" } else { "+" };
    let abs = minutes.abs();
    let hours = abs / 60;
    let mins = abs % 60;
    if mins == 0 {
        format!("UTC{sign}{hours}")
    } else {
        format!("UTC{sign}{hours}:{mins:02}")
    }
}

fn fixed_value_from_minutes(minutes: i32) -> String {
    if minutes == 0 {
        return "UTC".to_string();
    }
    let sign = if minutes < 0 { "-" } else { "+" };
    let abs = minutes.abs();
    format!("UTC{sign}{:02}:{:02}", abs / 60, abs % 60)
}

fn parse_fixed_value(value: &str) -> Option<i32> {
    let rest = value.strip_prefix("UTC")?;
    if rest.len() != 6 || !rest.is_ascii() {
        return None;
    }
    let sign = match rest.as_bytes()[0] {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    if rest.as_bytes()[3] != b':' {
        return None;
    }
    let hour_text = &rest[1..3];
    let minute_text = &rest[4..6];
    if !hour_text.bytes().all(|b| b.is_ascii_digit())
        || !minute_text.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let hour: i32 = hour_text.parse().ok()?;
    let minute: i32 = minute_text.parse().ok()?;
    if minute > 59 || hour > 23 {
        return None;
    }
    let total = sign * (hour * 60 + minute);
    if !(-12 * 60..=14 * 60).contains(&total) {
        return None;
    }
    Some(total)
}

fn parse_offset_label(label: &str) -> Option<i32> {
    let rest = label.strip_prefix("UTC")?;
    if rest.is_empty() {
        return Some(0);
    }
    let sign = match rest.as_bytes().first().copied()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let body = &rest[1..];
    let (hour_text, minute_text) = match body.split_once(':') {
        Some((hour, minute)) => (hour, Some(minute)),
        None => (body, None),
    };
    let hour: i32 = hour_text.parse().ok()?;
    let minute: i32 = match minute_text {
        Some(minute) => minute.parse().ok()?,
        None => 0,
    };
    if minute > 59 {
        return None;
    }
    Some(sign * (hour * 60 + minute))
}

fn parse_offset_query(raw: &str) -> Option<i32> {
    let compact = lower_no_spaces(raw);
    if compact.is_empty() {
        return None;
    }
    let (has_prefix, rest) = if let Some(rest) = compact.strip_prefix("utc") {
        (true, rest)
    } else if let Some(rest) = compact.strip_prefix("gmt") {
        (true, rest)
    } else {
        (false, compact.as_str())
    };
    let (sign, body) = if let Some(rest) = rest.strip_prefix('+') {
        (1, rest)
    } else if let Some(rest) = rest.strip_prefix('-') {
        (-1, rest)
    } else {
        if !has_prefix {
            return None;
        }
        (1, rest)
    };
    if body.is_empty() || !body.is_ascii() {
        return None;
    }

    let (hour_text, minute_text) = if let Some((hour, minute)) = body.split_once(':') {
        (hour, Some(minute))
    } else {
        match body.len() {
            1 | 2 => (body, None),
            3 => (&body[..1], Some(&body[1..])),
            4 => (&body[..2], Some(&body[2..])),
            _ => return None,
        }
    };
    if hour_text.is_empty()
        || hour_text.len() > 2
        || !hour_text.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let minute = match minute_text {
        Some(minute) => {
            if minute.is_empty()
                || minute.len() > 2
                || !minute.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            minute.parse::<i32>().ok()?
        }
        None => 0,
    };
    if minute > 59 {
        return None;
    }
    let hour: i32 = hour_text.parse().ok()?;
    let total = sign * (hour * 60 + minute);
    if !(-12 * 60..=14 * 60).contains(&total) {
        return None;
    }
    Some(total)
}

fn zone_aliases(zone: &str) -> &'static str {
    match zone {
        "Asia/Jakarta" => "wib west indonesia time jkt",
        "Asia/Makassar" => "wita central indonesia time",
        "Asia/Jayapura" => "wit east indonesia time",
        "Asia/Tokyo" => "jst japan",
        "Asia/Seoul" => "kst korea",
        "Asia/Shanghai" => "cst china beijing",
        "Asia/Hong_Kong" => "hkt",
        "Asia/Singapore" => "sgt",
        "Asia/Kuala_Lumpur" => "malaysia",
        "Asia/Bangkok" => "ict thailand",
        "Asia/Kolkata" => "ist india",
        "Asia/Dubai" => "gst uae",
        "Europe/London" => "gmt bst uk britain",
        "Europe/Paris" => "cet cest france",
        "Europe/Berlin" => "cet cest germany",
        "America/New_York" => "est edt usa east",
        "America/Chicago" => "cst cdt usa central",
        "America/Denver" => "mst mdt usa mountain",
        "America/Los_Angeles" => "pst pdt usa west",
        "Australia/Sydney" => "aest aedt australia",
        "Pacific/Auckland" => "nzst nzdt new zealand",
        _ => "",
    }
}

fn fixed_option(minutes: i32) -> TimeZoneOption {
    let offset = offset_short_label(minutes);
    let name = format!("Fixed offset ({offset})");
    let label = name.clone();
    let value = fixed_value_from_minutes(minutes);
    TimeZoneOption {
        value_search: compact_name(&value),
        name_search: format!("{} {}", compact_name(&name), compact_name("fixed offset no dst daylight saving")),
        value,
        label,
        name,
        detail: "No daylight saving".to_string(),
        offset_minutes: minutes,
        is_auto: false,
    }
}

fn build_options(now_ms: f64) -> Vec<TimeZoneOption> {
    let browser = browser_zone();
    let auto_offset_label = time_zone_offset_label(now_ms, &browser);
    let auto_offset_minutes = parse_offset_label(&auto_offset_label).unwrap_or(0);
    let auto_detail = if browser.eq_ignore_ascii_case("UTC") || auto_offset_label == "UTC" {
        browser.clone()
    } else {
        format!("{browser} · {auto_offset_label}")
    };

    let mut options = vec![
        TimeZoneOption {
            value: AUTO_VALUE.to_string(),
            label: format!("Auto ({auto_offset_label})"),
            name: "Auto (browser)".to_string(),
            detail: auto_detail,
            name_search: compact_name("auto browser current local system"),
            value_search: AUTO_VALUE.to_string(),
            offset_minutes: auto_offset_minutes,
            is_auto: true,
        },
        TimeZoneOption {
            value: "UTC".to_string(),
            label: "UTC".to_string(),
            name: "UTC".to_string(),
            detail: "UTC+0".to_string(),
            name_search: format!("utc {}", compact_name("coordinated universal time gmt greenwich")),
            value_search: "utc".to_string(),
            offset_minutes: 0,
            is_auto: false,
        },
    ];

    let zones = supported_time_zones();
    let mut names: Vec<String> = Vec::new();
    for index in 0..zones.length() {
        if let Some(zone) = zones.get(index).as_string() {
            if zone != "UTC" {
                names.push(zone);
            }
        }
    }
    names.sort_by_key(|zone| zone.to_lowercase());

    for zone in names {
        let offset_label = time_zone_offset_label(now_ms, &zone);
        let offset_minutes = parse_offset_label(&offset_label).unwrap_or(0);
        let aliases = zone_aliases(&zone);
        let name_search = if aliases.is_empty() {
            compact_name(&zone)
        } else {
            format!("{} {}", compact_name(&zone), compact_name(aliases))
        };
        let label = format!("{zone} ({offset_label})");
        options.push(TimeZoneOption {
            value_search: compact_name(&zone),
            name_search,
            value: zone.clone(),
            label,
            name: zone,
            detail: offset_label,
            offset_minutes,
            is_auto: false,
        });
    }

    options
}

fn is_valid_selection(value: &str, options: &[TimeZoneOption]) -> bool {
    value == AUTO_VALUE
        || parse_fixed_value(value).is_some()
        || options.iter().any(|option| option.value == value)
}

fn label_for_value(state: &Rc<RefCell<PickerState>>, value: &str) -> String {
    {
        let current = state.borrow();
        if let Some(option) = current.options.iter().find(|option| option.value == value) {
            return option.label.clone();
        }
    }
    if let Some(minutes) = parse_fixed_value(value) {
        return format!("Fixed offset ({})", offset_short_label(minutes));
    }
    value.to_string()
}

fn label_for_selection(state: &Rc<RefCell<PickerState>>) -> String {
    let selected = state.borrow().selected.clone();
    label_for_value(state, &selected)
}

fn set_list_visibility(open: bool) {
    let list = by_id("timezone-list");
    let input = by_id("timezone-search");
    if open {
        list.remove_attribute("hidden").ok();
        input.set_attribute("aria-expanded", "true").ok();
    } else {
        list.set_attribute("hidden", "").ok();
        input.set_attribute("aria-expanded", "false").ok();
        input.remove_attribute("aria-activedescendant").ok();
    }
}

fn append_option(
    doc: &Document,
    list: &Element,
    option: &TimeZoneOption,
    index: usize,
    active: Option<usize>,
    selected: &str,
) {
    let mut class = String::from("timezone-option");
    if active == Some(index) {
        class.push_str(" is-active");
    }
    if option.value == selected {
        class.push_str(" is-selected");
    }

    let button = el(doc, "button", Some(&class), None);
    button.set_attribute("type", "button").ok();
    button.set_attribute("role", "option").ok();
    button.set_attribute("data-value", &option.value).ok();
    button.set_attribute("tabindex", "-1").ok();
    button
        .set_attribute(
            "aria-selected",
            if option.value == selected { "true" } else { "false" },
        )
        .ok();

    append(
        &button,
        &el(doc, "span", Some("timezone-option-name"), Some(&option.name)),
    );
    append(
        &button,
        &el(
            doc,
            "span",
            Some("timezone-option-detail"),
            Some(&option.detail),
        ),
    );
    append(list, &button);
}

fn render_list(state: &Rc<RefCell<PickerState>>) {
    let doc = document();
    let list = by_id("timezone-list");
    clear(&list);

    let current = state.borrow();
    let total = current.filtered.len() + usize::from(current.fixed.is_some());
    if total == 0 {
        append(
            &list,
            &el(
                &doc,
                "div",
                Some("timezone-empty"),
                Some("No matching time zone."),
            ),
        );
        return;
    }

    let mut index = 0usize;
    if let Some(option) = &current.fixed {
        append_option(
            &doc,
            &list,
            option,
            index,
            current.active,
            &current.selected,
        );
        index += 1;
    }
    for option_index in &current.filtered {
        if let Some(option) = current.options.get(*option_index) {
            append_option(
                &doc,
                &list,
                option,
                index,
                current.active,
                &current.selected,
            );
            index += 1;
        }
    }

    if let Some(active) = current.active {
        scroll_option_into_view("timezone-list", active as u32);
    }

    if current.truncated {
        append(
            &list,
            &el(
                &doc,
                "div",
                Some("timezone-hint"),
                Some("Showing first matches — keep typing to narrow."),
            ),
        );
    }
}

fn refresh_filter(state: &Rc<RefCell<PickerState>>, query: &str) {
    let offset_query = parse_offset_query(query);
    let name_query = compact_name(query);
    let trimmed = query.trim();
    let include_fixed = if trimmed.is_empty() {
        let selected = state.borrow().selected.clone();
        parse_fixed_value(&selected).map(fixed_option)
    } else {
        offset_query.filter(|minutes| *minutes != 0).map(fixed_option)
    };

    let (filtered, truncated) = {
        let current = state.borrow();
        let limit = if trimmed.is_empty() {
            usize::MAX
        } else {
            MAX_RESULTS
        };
        let mut scored: Vec<(u8, usize)> = Vec::new();

        if trimmed.is_empty() {
            scored = (0..current.options.len()).map(|index| (0u8, index)).collect();
        } else {
            for (index, option) in current.options.iter().enumerate() {
                let mut score: Option<u8> = None;
                if !name_query.is_empty() {
                    if option.value_search == name_query
                        || compact_name(&option.label) == name_query
                    {
                        score = Some(0);
                    } else if option
                        .name_search
                        .split_whitespace()
                        .any(|token| token.starts_with(&name_query))
                    {
                        score = Some(1);
                    } else if option.name_search.contains(&name_query) {
                        score = Some(2);
                    }
                }
                if score.is_none() {
                    if let Some(target) = offset_query {
                        if !option.is_auto && option.offset_minutes == target {
                            score = Some(3);
                        }
                    }
                }
                if let Some(score) = score {
                    scored.push((score, index));
                }
            }
            scored.sort_by(|left, right| left.0.cmp(&right.0).then(left.1.cmp(&right.1)));
        }

        let truncated = scored.len() > limit;
        let indices = scored
            .into_iter()
            .take(limit)
            .map(|(_, index)| index)
            .collect();
        (indices, truncated)
    };

    let mut current = state.borrow_mut();
    let has_fixed = include_fixed.is_some();
    current.fixed = include_fixed;
    current.filtered = filtered;
    current.truncated = truncated;
    let total = current.filtered.len() + usize::from(has_fixed);
    current.active = if total == 0 {
        None
    } else if trimmed.is_empty() {
        if has_fixed {
            Some(0)
        } else {
            let selected_position = current
                .options
                .iter()
                .position(|option| option.value == current.selected);
            selected_position
                .and_then(|position| {
                    current
                        .filtered
                        .iter()
                        .position(|index| *index == position)
                })
                .or(Some(0))
        }
    } else {
        Some(0)
    };
    drop(current);

    render_list(state);
}

fn open_picker(state: &Rc<RefCell<PickerState>>) {
    {
        let mut current = state.borrow_mut();
        if current.open {
            return;
        }
        current.open = true;
        current.query.clear();
    }
    set_list_visibility(true);
    refresh_filter(state, "");
}

fn close_picker(state: &Rc<RefCell<PickerState>>, restore_label: bool) {
    {
        let mut current = state.borrow_mut();
        current.open = false;
        current.query.clear();
        current.fixed = None;
        current.active = None;
        current.truncated = false;
    }
    set_list_visibility(false);
    if restore_label {
        let label = label_for_selection(state);
        if let Ok(input) = by_id("timezone-search").dyn_into::<HtmlInputElement>() {
            input.set_value(&label);
        }
    }
}

fn choose_value(state: &Rc<RefCell<PickerState>>, value: &str, notify: bool) {
    {
        let mut current = state.borrow_mut();
        current.selected = value.to_string();
    }
    let hidden = by_id("timezone-select")
        .dyn_into::<HtmlInputElement>()
        .expect("timezone hidden input not found");
    hidden.set_value(value);
    close_picker(state, true);
    if let Ok(input) = by_id("timezone-search").dyn_into::<HtmlInputElement>() {
        input.blur().ok();
    }
    if notify {
        if let Ok(event) = Event::new("change") {
            hidden.dispatch_event(&event).ok();
        }
    }
}

fn move_active(state: &Rc<RefCell<PickerState>>, delta: i32) {
    let len = {
        let current = state.borrow();
        current.filtered.len() + usize::from(current.fixed.is_some())
    };
    if len == 0 {
        return;
    }
    {
        let mut current = state.borrow_mut();
        let next = match (current.active, delta >= 0) {
            (Some(index), true) => (index + 1) % len,
            (Some(index), false) => (index + len - 1) % len,
            (None, true) => 0,
            (None, false) => len - 1,
        };
        current.active = Some(next);
    }
    render_list(state);
}

fn value_for_active(state: &Rc<RefCell<PickerState>>) -> Option<String> {
    let current = state.borrow();
    let active = current.active.unwrap_or(0);
    if current.fixed.is_some() && active == 0 {
        return current.fixed.as_ref().map(|option| option.value.clone());
    }
    let offset = usize::from(current.fixed.is_some());
    current
        .filtered
        .get(active.saturating_sub(offset))
        .and_then(|index| current.options.get(*index))
        .map(|option| option.value.clone())
}

pub fn init_picker() {
    let now_ms = js_sys::Date::now();
    let options = build_options(now_ms);
    let stored = selected_selection();
    let initial = if is_valid_selection(&stored, &options) {
        stored
    } else {
        save_selection(AUTO_VALUE);
        AUTO_VALUE.to_string()
    };

    let state = Rc::new(RefCell::new(PickerState {
        options,
        selected: initial.clone(),
        query: String::new(),
        filtered: Vec::new(),
        fixed: None,
        active: None,
        open: false,
        truncated: false,
    }));

    let hidden = by_id("timezone-select")
        .dyn_into::<HtmlInputElement>()
        .expect("timezone hidden input not found");
    hidden.set_value(&initial);
    let input = by_id("timezone-search")
        .dyn_into::<HtmlInputElement>()
        .expect("timezone search input not found");
    input.set_value(&label_for_value(&state, &initial));

    let state_focus = Rc::clone(&state);
    let on_focus = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_event: Event| {
        if !state_focus.borrow().open {
            open_picker(&state_focus);
        }
        if let Ok(input) = by_id("timezone-search").dyn_into::<HtmlInputElement>() {
            input.select();
        }
    }));
    input
        .add_event_listener_with_callback("focus", on_focus.as_ref().unchecked_ref())
        .expect("failed to attach timezone focus listener");
    on_focus.forget();

    let state_click = Rc::clone(&state);
    let on_click = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_event: Event| {
        if !state_click.borrow().open {
            open_picker(&state_click);
        }
        if let Ok(input) = by_id("timezone-search").dyn_into::<HtmlInputElement>() {
            input.select();
        }
    }));
    input
        .add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())
        .expect("failed to attach timezone click listener");
    on_click.forget();

    let state_input = Rc::clone(&state);
    let on_input = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_event: Event| {
        let query = input_value("timezone-search");
        {
            let mut current = state_input.borrow_mut();
            current.open = true;
            current.query = query.clone();
        }
        set_list_visibility(true);
        refresh_filter(&state_input, &query);
    }));
    input
        .add_event_listener_with_callback("input", on_input.as_ref().unchecked_ref())
        .expect("failed to attach timezone input listener");
    on_input.forget();

    let state_key = Rc::clone(&state);
    let on_keydown = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |event: Event| {
        let Ok(event) = event.dyn_into::<KeyboardEvent>() else {
            return;
        };
        let key = event.key();
        let ctrl = event.ctrl_key() || event.meta_key() || event.alt_key();
        let is_erase = key == "Backspace" || key == "Delete";
        let is_printable = key.chars().count() == 1 && !ctrl;

        if !ctrl && (is_printable || is_erase) {
            let current = input_value("timezone-search");
            let label = label_for_selection(&state_key);
            if current == label {
                if let Ok(input) = by_id("timezone-search").dyn_into::<HtmlInputElement>() {
                    input.set_value("");
                }
                {
                    let mut state = state_key.borrow_mut();
                    state.open = true;
                    state.query.clear();
                }
                set_list_visibility(true);
                refresh_filter(&state_key, "");
            }
        }

        match key.as_str() {
            "ArrowDown" => {
                event.prevent_default();
                if !state_key.borrow().open {
                    open_picker(&state_key);
                }
                move_active(&state_key, 1);
            }
            "ArrowUp" => {
                event.prevent_default();
                if !state_key.borrow().open {
                    open_picker(&state_key);
                }
                move_active(&state_key, -1);
            }
            "Enter" => {
                if state_key.borrow().open {
                    event.prevent_default();
                    if let Some(value) = value_for_active(&state_key) {
                        choose_value(&state_key, &value, true);
                    }
                }
            }
            "Escape" => {
                if state_key.borrow().open {
                    event.prevent_default();
                    close_picker(&state_key, true);
                    if let Ok(input) = by_id("timezone-search").dyn_into::<HtmlInputElement>() {
                        input.blur().ok();
                    }
                }
            }
            "Tab" => {
                if state_key.borrow().open {
                    close_picker(&state_key, true);
                }
            }
            _ => {}
        }
    }));
    input
        .add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref())
        .expect("failed to attach timezone keydown listener");
    on_keydown.forget();

    let list = by_id("timezone-list");
    let on_list_mousedown = Closure::<dyn FnMut(Event)>::wrap(Box::new(|event: Event| {
        event.prevent_default();
    }));
    list.add_event_listener_with_callback(
        "mousedown",
        on_list_mousedown.as_ref().unchecked_ref(),
    )
    .expect("failed to attach timezone list mousedown listener");
    on_list_mousedown.forget();

    let state_pick = Rc::clone(&state);
    let on_list_click = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |event: Event| {
        let Some(target) = event.target() else {
            return;
        };
        let Ok(target) = target.dyn_into::<Element>() else {
            return;
        };
        let Ok(Some(option)) = target.closest(".timezone-option") else {
            return;
        };
        if let Some(value) = option.get_attribute("data-value") {
            choose_value(&state_pick, &value, true);
        }
    }));
    list.add_event_listener_with_callback("click", on_list_click.as_ref().unchecked_ref())
        .expect("failed to attach timezone list click listener");
    on_list_click.forget();

    let state_outside = Rc::clone(&state);
    let on_outside_click = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |event: Event| {
        if !state_outside.borrow().open {
            return;
        }
        let Some(target) = event.target() else {
            return;
        };
        let Ok(node) = target.dyn_into::<Node>() else {
            return;
        };
        let combo = by_id("timezone-combo");
        if !combo.contains(Some(&node)) {
            close_picker(&state_outside, true);
            if let Ok(input) = by_id("timezone-search").dyn_into::<HtmlInputElement>() {
                input.blur().ok();
            }
        }
    }));
    document()
        .add_event_listener_with_callback("click", on_outside_click.as_ref().unchecked_ref())
        .expect("failed to attach timezone outside click listener");
    on_outside_click.forget();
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
