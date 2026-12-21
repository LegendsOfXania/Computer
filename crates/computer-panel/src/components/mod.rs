mod action;
mod editor;
mod header;
mod icon;

use dioxus::prelude::*;
use crate::components::editor::Editor;
use crate::components::header::Header;

#[component]
pub fn Panel() -> Element {
    rsx! {
        Stylesheet { href: asset!("/assets/style/dx-components-theme.css") }
        Stylesheet { href: asset!("assets/style/editor/flow.css") }

        document::Link { rel: "icon", href: asset!("/assets/favicon.ico") }

        Editor {
            Header {}
            //todo inspector
        }
    }
}