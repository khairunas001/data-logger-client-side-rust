mod api;
mod dom;
mod timezone;
mod types;
mod views;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gloo_timers::future::TimeoutFuture;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::Event;

use crate::dom::by_id;
use crate::types::LogEntry;
use crate::views::{chart, current, get_loggers, table};

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Table,
    Chart,
    Both,
    GetLoggers,
}

impl View {
    fn label(self) -> &'static str {
        match self {
            View::Table => "Table",
            View::Chart => "Chart",
            View::Both => "Chart & Table",
            View::GetLoggers => "Get Loggers",
        }
    }
}

#[wasm_bindgen(start)]
pub fn run_app() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    timezone::init_select();

    let active_view = Rc::new(Cell::new(View::Table));
    let latest_logs = Rc::new(RefCell::new(Vec::<LogEntry>::new()));
    let query_state = get_loggers::init();

    bind_nav(&active_view, &latest_logs);
    bind_timezone(&active_view, &latest_logs, &query_state);

    current::render_clock();
    show_view(View::Table, &active_view);
    render_active_view(View::Table, &latest_logs.borrow());

    let view_loop = Rc::clone(&active_view);
    let logs_loop = Rc::clone(&latest_logs);
    spawn_local(async move {
        loop {
            current::render_clock();

            match api::fetch_current().await {
                Ok(entry) => current::render_current(entry.as_ref()),
                Err(err) => {
                    web_sys::console::error_1(&format!("currentvalue failed: {err}").into());
                    current::render_current(None);
                }
            }

            match api::fetch_logs().await {
                Ok(logs) => {
                    *logs_loop.borrow_mut() = logs;
                    render_active_view(view_loop.get(), &logs_loop.borrow());
                }
                Err(err) => {
                    web_sys::console::error_1(&format!("loggers failed: {err}").into());
                }
            }

            TimeoutFuture::new(1000).await;
        }
    });

    Ok(())
}

fn bind_nav(active_view: &Rc<Cell<View>>, latest_logs: &Rc<RefCell<Vec<LogEntry>>>) {
    let items = [
        ("btn-table", View::Table),
        ("btn-chart", View::Chart),
        ("btn-both", View::Both),
        ("btn-get", View::GetLoggers),
    ];

    for (id, view) in items {
        let button = by_id(id);
        let active = Rc::clone(active_view);
        let logs = Rc::clone(latest_logs);
        let handler = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_event: Event| {
            show_view(view, &active);
            render_active_view(view, &logs.borrow());
        }));
        button
            .add_event_listener_with_callback("click", handler.as_ref().unchecked_ref())
            .expect("failed to attach navigation listener");
        handler.forget();
    }

    let toggle = by_id("nav-toggle");
    let toggle_handler = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_event: Event| {
        let expanded = by_id("nav-toggle")
            .get_attribute("aria-expanded")
            .as_deref()
            == Some("true");
        set_menu_open(!expanded);
    }));
    toggle
        .add_event_listener_with_callback("click", toggle_handler.as_ref().unchecked_ref())
        .expect("failed to attach menu toggle listener");
    toggle_handler.forget();

    let outside_handler = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |event: Event| {
        let Some(target) = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
        else {
            return;
        };
        let Some(navbar) = dom::document().get_element_by_id("navbar") else {
            return;
        };
        if !navbar.contains(Some(&target)) {
            set_menu_open(false);
        }
    }));
    dom::document()
        .add_event_listener_with_callback("click", outside_handler.as_ref().unchecked_ref())
        .expect("failed to attach outside click listener");
    outside_handler.forget();
}

fn bind_timezone(
    active_view: &Rc<Cell<View>>,
    latest_logs: &Rc<RefCell<Vec<LogEntry>>>,
    query_state: &Rc<RefCell<get_loggers::QueryState>>,
) {
    let select = by_id("timezone-select");
    let active = Rc::clone(active_view);
    let logs = Rc::clone(latest_logs);
    let query = Rc::clone(query_state);
    let handler = Closure::<dyn FnMut(Event)>::wrap(Box::new(move |_event: Event| {
        let selection = timezone::select_value();
        timezone::save_selection(&selection);
        current::render_clock();
        render_active_view(active.get(), &logs.borrow());
        get_loggers::rerender(&query);
    }));
    select
        .add_event_listener_with_callback("change", handler.as_ref().unchecked_ref())
        .expect("failed to attach timezone listener");
    handler.forget();
}

fn set_menu_open(open: bool) {
    if let Some(navbar) = dom::document().get_element_by_id("navbar") {
        navbar
            .set_attribute("class", if open { "navbar open" } else { "navbar" })
            .ok();
    }
    if let Some(toggle) = dom::document().get_element_by_id("nav-toggle") {
        toggle
            .set_attribute("aria-expanded", if open { "true" } else { "false" })
            .ok();
    }
}

fn show_view(view: View, active_view: &Rc<Cell<View>>) {
    active_view.set(view);

    let sections = [
        ("view-table", View::Table),
        ("view-chart", View::Chart),
        ("view-both", View::Both),
        ("view-get-loggers", View::GetLoggers),
    ];
    for (id, candidate) in sections {
        if let Some(section) = dom::document().get_element_by_id(id) {
            if candidate == view {
                section.remove_attribute("hidden").ok();
            } else {
                section.set_attribute("hidden", "").ok();
            }
        }
    }

    let buttons = [
        ("btn-table", View::Table),
        ("btn-chart", View::Chart),
        ("btn-both", View::Both),
        ("btn-get", View::GetLoggers),
    ];
    for (id, candidate) in buttons {
        if let Some(button) = dom::document().get_element_by_id(id) {
            if candidate == view {
                button.set_attribute("class", "nav-tab active").ok();
            } else {
                button.set_attribute("class", "nav-tab").ok();
            }
        }
    }

    if let Some(label) = dom::document().get_element_by_id("nav-current") {
        label.set_text_content(Some(view.label()));
    }
    set_menu_open(false);
}

fn render_active_view(view: View, logs: &[LogEntry]) {
    match view {
        View::Table => table::render_table("table-single", logs),
        View::Chart => chart::render_chart("chart-single", logs),
        View::Both => {
            chart::render_chart("chart-both", logs);
            table::render_table("table-both", logs);
        }
        View::GetLoggers => {}
    }
}
