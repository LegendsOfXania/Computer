use std::rc::Rc;

use computer_model::page::Page;
use dioxus::prelude::*;

use crate::components::{action::use_actions, icon::Icon};

#[css_module("assets/style/header/library/details.css")]
struct Styles;

#[component]
fn Input(
    #[props(default)] class: &'static str,
    #[props(default = "text")] r#type: &'static str,
    #[props(default)] placeholder: &'static str,
    value: String,
    onchange: EventHandler<String>,
) -> Element {
    let mut mounted = use_signal(|| None::<Rc<MountedData>>);

    rsx! {
        input {
            class,
            r#type,
            placeholder,
            value,
            onmounted: move |event| mounted.set(Some(event.data())),
            onkeydown: move |event| {
                if event.key() == Key::Named(NamedKey::Enter)
                    && let Some(element) = mounted()
                {
                    spawn(async move {
                        _ = element.set_focus(false).await;
                    });
                }
            },
            onchange: move |event| onchange.call(event.value()),
        }
    }
}

#[component]
fn Field(icon: &'static str, label: &'static str, children: Element) -> Element {
    rsx! {
        label { class: Styles::field,
            span { class: Styles::label,
                Icon { name: icon }
                "{label}"
            }
            {children}
        }
    }
}

#[component]
pub fn Details(page: Page, editing: Signal<bool>) -> Element {
    let actions = use_actions();
    let id = page.id;
    let mut editing = editing;

    rsx! {
        section {
            class: Styles::details,
            onfocusin: move |_| editing.set(true),
            onfocusout: move |_| editing.set(false),

            div { class: Styles::head,
                div { class: Styles::title,
                    Icon { name: page.kind.icon() }
                    Input {
                        class: &Styles::name,
                        value: page.name.clone(),
                        onchange: move |value: String| {
                            let name = value.trim().to_owned();
                            if !name.is_empty() {
                                spawn(async move {
                                    actions.edit_page(id, move |page| page.name = name).await;
                                });
                            }
                        },
                    }
                }
                code { class: Styles::id, "{page.id}" }
            }

            Field { icon: page.kind.icon(), label: "Kind",
                span { class: Styles::value, "{page.kind.as_str()}" }
            }

            Field { icon: "list-box", label: "Entries",
                span { class: Styles::value, "{page.entries.len()}" }
            }

            Field { icon: "arrow-big-up-dash", label: "Priority",
                Input {
                    r#type: "number",
                    value: page.priority.to_string(),
                    onchange: move |value: String| {
                        if let Ok(priority) = value.parse::<i32>() {
                            spawn(async move {
                                actions.edit_page(id, move |page| page.priority = priority).await;
                            });
                        }
                    },
                }
            }

            Field { icon: "folder", label: "Chapter",
                Input {
                    placeholder: "Root",
                    value: page.chapter.clone().unwrap_or_default(),
                    onchange: move |value: String| {
                        let chapter = value.trim().to_owned();
                        spawn(async move {
                            actions
                                .edit_page(
                                    id,
                                    move |page| page.chapter = (!chapter.is_empty()).then_some(chapter),
                                )
                                .await;
                        });
                    },
                }
            }

            button {
                class: Styles::delete,
                r#type: "button",
                title: "Delete this page.",
                "aria-label": "Delete this page.",
                onclick: move |_| {
                    spawn(async move {
                        actions.delete_page(id).await;
                    });

                    editing.set(false);
                },

                Icon { name: "trash" }
            }
        }
    }
}
