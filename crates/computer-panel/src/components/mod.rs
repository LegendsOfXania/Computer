mod action;
mod editor;
mod header;

use dioxus::prelude::*;
use crate::components::editor::Editor;

#[component]
pub fn Panel() -> Element {
    rsx! {
        Stylesheet { href: asset!("/assets/style/dx-components-theme.css") }
        document::Link { rel: "icon", href: asset!("/assets/favicon.ico") }

        Editor {}
    }
}