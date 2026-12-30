use web_sys::{Document, Element};

use crate::dom::{append, by_id, clear, document};
use crate::timezone;
use crate::types::LogEntry;

const SVG_NS: &str = "http://www.w3.org/2000/svg";

struct Layout {
    width: f64,
    height: f64,
    margin_left: f64,
    margin_right: f64,
    margin_top: f64,
    margin_bottom: f64,
    tick_font: &'static str,
    axis_font: &'static str,
    empty_font: &'static str,
    max_x_labels: usize,
    dot_radius: f64,
    x_label_gap: f64,
    y_title_x: f64,
}

fn layout_for(container: &Element) -> Layout {
    let measured = container.client_width() as f64;
    let compact = measured > 0.0 && measured < 420.0;

    if compact {
        Layout {
            width: measured.clamp(280.0, 419.0),
            height: 240.0,
            margin_left: 42.0,
            margin_right: 12.0,
            margin_top: 16.0,
            margin_bottom: 44.0,
            tick_font: "10.5",
            axis_font: "11",
            empty_font: "12.5",
            max_x_labels: 3,
            dot_radius: 2.6,
            x_label_gap: 19.0,
            y_title_x: 10.0,
        }
    } else {
        let width = if measured > 0.0 {
            measured.clamp(420.0, 1100.0)
        } else {
            800.0
        };
        let height = if width < 720.0 { 330.0 } else { 380.0 };
        Layout {
            width,
            height,
            margin_left: 64.0,
            margin_right: 22.0,
            margin_top: 22.0,
            margin_bottom: 56.0,
            tick_font: "11.5",
            axis_font: "12.5",
            empty_font: "15",
            max_x_labels: 5,
            dot_radius: 3.0,
            x_label_gap: 24.0,
            y_title_x: 17.0,
        }
    }
}

fn svg_el(doc: &Document, tag: &str) -> Element {
    doc.create_element_ns(Some(SVG_NS), tag)
        .expect("failed to create SVG element")
}

fn svg_text(
    doc: &Document,
    text: &str,
    x: f64,
    y: f64,
    anchor: &str,
    size: &str,
    fill: &str,
) -> Element {
    let node = svg_el(doc, "text");
    node.set_attribute("x", &x.to_string()).ok();
    node.set_attribute("y", &y.to_string()).ok();
    node.set_attribute("text-anchor", anchor).ok();
    node.set_attribute("font-size", size).ok();
    node.set_attribute("fill", fill).ok();
    node.set_text_content(Some(text));
    node
}

pub fn render_chart(container_id: &str, loggers: &[LogEntry]) {
    let doc = document();
    let container = by_id(container_id);
    clear(&container);
    let layout = layout_for(&container);
    let zone = timezone::selected_zone();

    let svg = svg_el(&doc, "svg");
    svg.set_attribute("viewBox", &format!("0 0 {} {}", layout.width, layout.height))
        .ok();
    svg.set_attribute("class", "chart-svg").ok();
    svg.set_attribute("role", "img").ok();
    svg.set_attribute("aria-label", "Temperature chart over time")
        .ok();

    if loggers.is_empty() {
        append(
            &svg,
            &svg_text(
                &doc,
                "No data yet",
                layout.width / 2.0,
                layout.height / 2.0,
                "middle",
                layout.empty_font,
                "#8a95a3",
            ),
        );
        append(&container, &svg);
        return;
    }

    // The API returns newest first; draw the chart chronologically left to right.
    let mut series: Vec<&LogEntry> = loggers.iter().collect();
    series.reverse();

    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for entry in &series {
        if entry.suhu.is_finite() {
            min = min.min(entry.suhu);
            max = max.max(entry.suhu);
        }
    }
    if !min.is_finite() || !max.is_finite() {
        min = 0.0;
        max = 1.0;
    }
    if (max - min).abs() < f64::EPSILON {
        min -= 1.0;
        max += 1.0;
    }
    let padding = (max - min) * 0.18;
    let y_min = min - padding;
    let y_max = max + padding;

    let left = layout.margin_left;
    let top = layout.margin_top;
    let plot_w = layout.width - layout.margin_left - layout.margin_right;
    let plot_h = layout.height - layout.margin_top - layout.margin_bottom;

    let x_of = |index: usize| -> f64 {
        if series.len() <= 1 {
            left + plot_w / 2.0
        } else {
            left + (index as f64 / (series.len() - 1) as f64) * plot_w
        }
    };
    let y_of = |value: f64| -> f64 {
        top + (1.0 - (value - y_min) / (y_max - y_min)) * plot_h
    };

    // Horizontal grid lines and Y labels.
    let ticks = 4;
    for tick in 0..=ticks {
        let ratio = tick as f64 / ticks as f64;
        let value = y_min + (y_max - y_min) * ratio;
        let y = top + (1.0 - ratio) * plot_h;

        let line = svg_el(&doc, "line");
        line.set_attribute("x1", &left.to_string()).ok();
        line.set_attribute("x2", &(left + plot_w).to_string()).ok();
        line.set_attribute("y1", &y.to_string()).ok();
        line.set_attribute("y2", &y.to_string()).ok();
        line.set_attribute("stroke", "#dfe3e8").ok();
        line.set_attribute("stroke-width", "1").ok();
        if tick > 0 {
            line.set_attribute("stroke-dasharray", "4 4").ok();
        }
        append(&svg, &line);

        append(
            &svg,
            &svg_text(
                &doc,
                &format!("{value:.1}"),
                left - 10.0,
                y + 4.0,
                "end",
                layout.tick_font,
                "#5b6573",
            ),
        );
    }

    // X and Y axes.
    let x_axis = svg_el(&doc, "line");
    x_axis.set_attribute("x1", &left.to_string()).ok();
    x_axis.set_attribute("x2", &(left + plot_w).to_string()).ok();
    x_axis.set_attribute("y1", &(top + plot_h).to_string()).ok();
    x_axis.set_attribute("y2", &(top + plot_h).to_string()).ok();
    x_axis.set_attribute("stroke", "#c4cbd4").ok();
    append(&svg, &x_axis);

    let y_axis = svg_el(&doc, "line");
    y_axis.set_attribute("x1", &left.to_string()).ok();
    y_axis.set_attribute("x2", &left.to_string()).ok();
    y_axis.set_attribute("y1", &top.to_string()).ok();
    y_axis.set_attribute("y2", &(top + plot_h).to_string()).ok();
    y_axis.set_attribute("stroke", "#c4cbd4").ok();
    append(&svg, &y_axis);

    // X axis time labels, limited so they do not overlap on narrow screens.
    let label_count = series.len().min(layout.max_x_labels);
    for i in 0..label_count {
        let idx = if label_count == 1 {
            0
        } else {
            i * (series.len() - 1) / (label_count - 1)
        };
        let anchor = if i == 0 {
            "start"
        } else if i + 1 == label_count {
            "end"
        } else {
            "middle"
        };
        append(
            &svg,
            &svg_text(
                &doc,
                &short_time(&timezone::format_entry(series[idx], &zone).time),
                x_of(idx),
                top + plot_h + layout.x_label_gap,
                anchor,
                layout.tick_font,
                "#5b6573",
            ),
        );
    }

    // Axis titles.
    append(
        &svg,
        &svg_text(
            &doc,
            &format!(
                "Time ({})",
                timezone::format_ms(js_sys::Date::now(), &zone).offset
            ),
            left + plot_w / 2.0,
            layout.height - 10.0,
            "middle",
            layout.axis_font,
            "#5b6573",
        ),
    );
    let y_center = top + plot_h / 2.0;
    let y_title = svg_text(
        &doc,
        "Temperature (°C)",
        layout.y_title_x,
        y_center,
        "middle",
        layout.axis_font,
        "#5b6573",
    );
    y_title
        .set_attribute(
            "transform",
            &format!("rotate(-90 {} {y_center})", layout.y_title_x),
        )
        .ok();
    append(&svg, &y_title);

    // Data coordinates.
    let coords: Vec<(f64, f64)> = series
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.suhu.is_finite())
        .map(|(index, entry)| (x_of(index), y_of(entry.suhu)))
        .collect();

    // Flat area fill under the line.
    if coords.len() > 1 {
        let base_y = top + plot_h;
        let first_x = coords.first().map(|point| point.0).unwrap_or(left);
        let last_x = coords.last().map(|point| point.0).unwrap_or(left);
        let mut area_points: Vec<String> = coords
            .iter()
            .map(|(x, y)| format!("{x:.2},{y:.2}"))
            .collect();
        area_points.push(format!("{:.2},{:.2}", last_x, base_y));
        area_points.push(format!("{:.2},{:.2}", first_x, base_y));

        let area = svg_el(&doc, "polygon");
        area.set_attribute("points", &area_points.join(" ")).ok();
        area.set_attribute("fill", "#1d4e89").ok();
        area.set_attribute("fill-opacity", "0.07").ok();
        append(&svg, &area);
    }

    // Data line.
    let line_points: Vec<String> = coords
        .iter()
        .map(|(x, y)| format!("{x:.2},{y:.2}"))
        .collect();
    let polyline = svg_el(&doc, "polyline");
    polyline.set_attribute("fill", "none").ok();
    polyline.set_attribute("stroke", "#1d4e89").ok();
    polyline.set_attribute("stroke-width", "2.5").ok();
    polyline.set_attribute("stroke-linejoin", "round").ok();
    polyline.set_attribute("stroke-linecap", "round").ok();
    polyline.set_attribute("points", &line_points.join(" ")).ok();
    append(&svg, &polyline);

    // Data points.
    let radius = layout.dot_radius.to_string();
    for (x, y) in &coords {
        let circle = svg_el(&doc, "circle");
        circle.set_attribute("cx", &x.to_string()).ok();
        circle.set_attribute("cy", &y.to_string()).ok();
        circle.set_attribute("r", &radius).ok();
        circle.set_attribute("fill", "#ffffff").ok();
        circle.set_attribute("stroke", "#1d4e89").ok();
        circle.set_attribute("stroke-width", "2").ok();
        append(&svg, &circle);
    }

    append(&container, &svg);
}

fn short_time(waktu: &str) -> String {
    waktu.get(0..5).unwrap_or(waktu).to_string()
}
