use computer_model::{id::PageId, page::Page};
use dioxus::prelude::*;

use crate::components::{
    action::{Actions, use_actions},
    icon::Icon,
};

#[css_module("assets/style/header/library/details.css")]
struct Styles;

fn edit(actions: Actions, id: PageId, change: impl FnOnce(&mut Page) + 'static) {
    spawn(async move { actions.edit_page(id, change).await });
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

            div { class: Styles::title,
                Icon { name: page.kind.icon() }
                input {
                    class: Styles::name,
                    value: "{page.name}",
                    onchange: move |event| {
                        let name = event.value().trim().to_owned();
                        if !name.is_empty() {
                            edit(actions, id, move |page| page.name = name);
                        }
                    },
                }
            }
            code { class: Styles::id, "{page.id}" }

            Field { icon: page.kind.icon(), label: "Kind",
                span { class: Styles::kind, "{page.kind.as_str()}" }
            }
            Field { icon: "list-box", label: "Entries",
                span { class: Styles::kind, "{page.entries.len()}" }
            }
            Field { icon: "arrow-big-up-dash", label: "Priority",
                input {
                    r#type: "number",
                    value: "{page.priority}",
                    onchange: move |event| {
                        if let Ok(priority) = event.value().parse::<i32>() {
                            edit(actions, id, move |page| page.priority = priority);
                        }
                    },
                }
            }
            Field { icon: "folder", label: "Chapter",
                input {
                    value: page.chapter.as_deref().unwrap_or_default(),
                    placeholder: "Root",
                    onchange: move |event| {
                        let chapter = event.value().trim().to_owned();
                        edit(
                            actions,
                            id,
                            move |page| page.chapter = (!chapter.is_empty()).then_some(chapter),
                        );
                    },
                }
            }
        }
    }
}