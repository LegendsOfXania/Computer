use dioxus::prelude::*;

use crate::components::icon::Icon;

#[css_module("assets/style/header/library/empty.css")]
struct Styles;

#[component]
pub fn Empty(icon: &'static str, label: &'static str) -> Element {
    rsx! {
        div { class: Styles::empty,
            Icon { name: icon }
            span { "{label}" }
        }
    }
}
 