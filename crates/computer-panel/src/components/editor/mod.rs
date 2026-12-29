mod build;
mod graph;
mod layout;
mod menu;

use dioxus::prelude::*;

use graph::Graph;

#[css_module("assets/style/editor/editor.css")]
struct Styles;

#[component]
pub fn Editor(children: Element) -> Element {
    rsx! {
        Stylesheet { href: asset!("assets/style/editor/flow.css") }
        
        div {
            class: Styles::editor,

            main {
                class: Styles::content,
                {children}

                div {
                    class: Styles::graph,
                    Graph {}
                }
            }
        }
    }
}
