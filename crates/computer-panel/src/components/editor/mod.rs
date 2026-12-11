use dioxus::prelude::*;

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
                //todo flow
            }
        }
    }
}