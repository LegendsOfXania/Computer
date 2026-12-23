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
