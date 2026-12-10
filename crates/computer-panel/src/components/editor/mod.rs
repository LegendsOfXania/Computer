use dioxus::prelude::*;
use crate::components::header::Header;

#[css_module("assets/style/editor/editor.css")]
struct Styles;

#[component]
pub fn Editor() -> Element {
    rsx! {
        div { class: Styles::editor,
            Header {}

            main { class: Styles::content }
        }
    }
}