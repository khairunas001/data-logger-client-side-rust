use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::Event;

use crate::api;
use crate::dom::{append, by_id, clear, document, input_value, set_text};
use crate::timezone;
use crate::types::LogEntry;
use crate::views::table;

#[derive(Default)]
pub struct QueryState {
    pub results: Vec<LogEntry>,
    pub last_query: Option<(String, String, String)>,
}

pub fn init() -> Rc<RefCell<QueryState>> {
    let state = Rc::new(RefCell::new(QueryState::default()));
    let form = by_id("range-form");

    let state_submit = Rc::clone(&state);
    let submit = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |event: Event| {
        event.prevent_default();

        let tanggal = input_value("tanggal");
        let waktu_awal_raw = input_value("waktu-awal");
        let waktu_akhir_raw = input_value("waktu-akhir");

        if tanggal.is_empty() || waktu_awal_raw.is_empty() || waktu_akhir_raw.is_empty() {
            clear_query(&state_submit);
            set_text(&by_id("range-status"), "Date and time are required.");
            return;
        }

        let waktu_awal = normalize_time(&waktu_awal_raw);
        let waktu_akhir = normalize_time(&waktu_akhir_raw);
        let zone = timezone::selected_zone();

        let Some(start_ms) = timezone::local_datetime_to_utc_ms(&tanggal, &waktu_awal, &zone)
        else {
            clear_query(&state_submit);
            set_text(&by_id("range-status"), "Invalid date or time.");
            return;
        };
        let Some(end_ms) = timezone::local_datetime_to_utc_ms(&tanggal, &waktu_akhir, &zone)
        else {
            clear_query(&state_submit);
            set_text(&by_id("range-status"), "Invalid date or time.");
            return;
        };
        if end_ms < start_ms {
            clear_query(&state_submit);
            set_text(&by_id("range-status"), "End time must be after start time.");
            return;
        }

        let start_iso = timezone::ms_to_iso_utc(start_ms);
        let end_iso = timezone::ms_to_iso_utc(end_ms);

        set_text(&by_id("range-status"), "Loading...");
        clear(&by_id("range-result"));

        let state = Rc::clone(&state_submit);
        spawn_local(async move {
            let status = by_id("range-status");
            let result = by_id("range-result");
            match api::fetch_range(&start_iso, &end_iso).await {
                Ok(logs) => {
                    if logs.is_empty() {
                        set_text(&status, "No data for this range.");
                    } else {
                        set_text(&status, &format!("{} records found.", logs.len()));
                    }
                    table::render_result_table(&result, &logs);

                    let mut current = state.borrow_mut();
                    current.results = logs;
                    current.last_query = Some((tanggal, waktu_awal_raw, waktu_akhir_raw));
                }
                Err(err) => {
                    web_sys::console::error_1(&format!("fetch range failed: {err}").into());
                    set_text(&status, "Failed to load data. Please try again.");
                    clear(&result);
                    let mut current = state.borrow_mut();
                    current.results.clear();
                    current.last_query = None;
                }
            }
        });
    }));
    form.add_event_listener_with_callback("submit", submit.as_ref().unchecked_ref())
        .expect("failed to attach submit listener");
    submit.forget();

    let download_btn = by_id("download-json");
    let state_download = Rc::clone(&state);
    let download = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_event: Event| {
        let current = state_download.borrow();
        if current.results.is_empty() {
            set_text(&by_id("range-status"), "No data to download yet.");
            return;
        }

        let json = match serde_json::to_string_pretty(&current.results) {
            Ok(json) => json,
            Err(err) => {
                web_sys::console::error_1(&format!("serialize failed: {err}").into());
                return;
            }
        };

        let (tanggal, awal, akhir) = current.last_query.clone().unwrap_or_default();
        let filename = format!(
            "logs_{}_{}_{}.json",
            tanggal,
            awal.replace(':', "-"),
            akhir.replace(':', "-")
        );
        let encoded = js_sys::encode_uri_component(&json)
            .as_string()
            .unwrap_or_default();
        let href = format!("data:application/json;charset=utf-8,{encoded}");

        let doc = document();
        let anchor = doc.create_element("a").expect("failed to create anchor");
        anchor.set_attribute("href", &href).ok();
        anchor.set_attribute("download", &filename).ok();
        anchor.set_attribute("style", "display:none;").ok();
        if let Some(body) = doc.body() {
            append(&body, &anchor);
        }
        if let Ok(link) = anchor.clone().dyn_into::<web_sys::HtmlAnchorElement>() {
            link.click();
        }
        if let Some(parent) = anchor.parent_node() {
            parent.remove_child(&anchor).ok();
        }
    }));
    download_btn
        .add_event_listener_with_callback("click", download.as_ref().unchecked_ref())
        .expect("failed to attach download listener");
    download.forget();

    state
}

pub fn rerender(state: &Rc<RefCell<QueryState>>) {
    let current = state.borrow();
    if !current.results.is_empty() {
        table::render_result_table(&by_id("range-result"), &current.results);
    }
}

fn clear_query(state: &Rc<RefCell<QueryState>>) {
    clear(&by_id("range-result"));
    let mut current = state.borrow_mut();
    current.results.clear();
    current.last_query = None;
}

fn normalize_time(value: &str) -> String {
    if value.len() == 5 {
        format!("{value}:00")
    } else {
        value.to_string()
    }
}
