use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlInputElement};

pub fn document() -> Document {
    web_sys::window()
        .expect("window tidak tersedia")
        .document()
        .expect("document tidak tersedia")
}

pub fn by_id(id: &str) -> Element {
    document()
        .get_element_by_id(id)
        .unwrap_or_else(|| panic!("element #{id} not found"))
}

pub fn input_value(id: &str) -> String {
    by_id(id)
        .dyn_into::<HtmlInputElement>()
        .map(|input| input.value())
        .unwrap_or_default()
}

pub fn el(doc: &Document, tag: &str, class: Option<&str>, text: Option<&str>) -> Element {
    let element = doc.create_element(tag).expect("gagal membuat element");
    if let Some(class) = class {
        element.set_attribute("class", class).ok();
    }
    if let Some(text) = text {
        element.set_text_content(Some(text));
    }
    element
}

pub fn append(parent: &Element, child: &Element) {
    parent.append_child(child).ok();
}

pub fn clear(element: &Element) {
    element.set_inner_html("");
}

pub fn set_text(element: &Element, text: &str) {
    element.set_text_content(Some(text));
}
