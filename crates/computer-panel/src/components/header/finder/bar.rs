use dioxus::prelude::*;

use crate::{
    components::icon::Icon,
    search::highlight,
    state::search::{SearchStoreExt, use_search},
};

#[css_module("assets/style/header/finder/bar.css")]
struct Styles;

#[component]
pub fn Bar() -> Element {
    let search = use_search();
    let text = search.query().cloned();
    let placeholder = search.pending().read().as_ref().map_or_else(
        || "Search or create...".to_owned(),
        |definition| format!("Choose a page for {}", definition.kind),
    );

    rsx! {
        div { class: Styles::head,
            label { class: Styles::bar,
                Icon { name: "search" }

                div { class: Styles::scroll,
                    div { class: Styles::track,
                        span { class: Styles::render, aria_hidden: "true",
                            if text.is_empty() {
                                span { class: Styles::placeholder, "{placeholder}" }
                            }
                            for (at , (part , operator)) in highlight(&text).into_iter().enumerate() {
                                span {
                                    key: "{at}",
                                    class: if operator { Styles::operator.to_string() },
                                    "{part}"
                                }
                            }
                        }
                        input {
                            class: Styles::input,
                            aria_label: "Finder",
                            autocomplete: "off",
                            spellcheck: "false",
                            size: "1",
                            value: "{text}",
                            onmounted: move |event| async move {
                                _ = event.set_focus(true).await;
                            },
                            oninput: move |event| search.query().set(event.value()),
                        }
                    }
                }
            }
        }
    }
}
