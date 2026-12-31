mod action;
mod editor;
mod header;
mod icon;
mod inspector;

use crate::components::editor::Editor;
use crate::components::header::Header;
use crate::components::inspector::Inspector;
use dioxus::prelude::*;

#[component]
pub fn Panel() -> Element {
    rsx! {
        Stylesheet { href: asset!("/assets/style/dx-components-theme.css") }

        document::Link { rel: "icon", href: asset!("/assets/favicon.ico") }

        Editor {
            Header {}
            Inspector {}
        }
    }
}