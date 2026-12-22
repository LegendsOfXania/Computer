use dioxus::prelude::*;

use crate::{
    components::icon::Icon,
    search::highlight,
    state::search::{SearchStoreExt, SearchStoreImplExt, use_search},
};

#[css_module("assets/style/header/finder/bar.css")]
struct Styles;

#[component]
pub fn Bar() -> Element {
    let search = use_search();
    let pending = search
        .pending()
        .read()
        .as_ref()
        .map(|definition| definition.kind.clone());

    let placeholder = if pending.is_some() {
        "Search a page..."
    } else {
        "Search or create..."
    };

    rsx! {
        div { class: Styles::head,
            Input { placeholder }

            if let Some(kind) = pending {
                Pending { kind }
            }
        }
    }
}

#[component]
fn Input(placeholder: &'static str) -> Element {
    let search = use_search();
    let text = search.query().cloned();

    rsx! {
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

#[component]
fn Pending(kind: String) -> Element {
    let mut search = use_search();

    rsx! {
        div { class: Styles::pending,
            span { "Choose a page for " b { "{kind}" } }
            button {
                class: Styles::cancel,
                onmousedown: move |event| event.prevent_default(),
                onclick: move |_| search.reset(),
                Icon { name: "close" }
                "Cancel"
            }
        }
    }
}