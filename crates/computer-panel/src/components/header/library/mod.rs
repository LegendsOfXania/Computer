mod details;
mod empty;
mod tree;

use computer_model::library::LibraryStoreExt;
use dioxus::prelude::*;

use super::dropdown::Dropdown;
use crate::state::{
    app::{AppStoreExt, use_app},
    ui::{UiStoreImplExt, use_ui},
};
use details::Details;
use empty::Empty;
use tree::{Tree, build};

#[css_module("assets/style/header/library/library.css")]
struct Styles;

#[component]
pub fn Library() -> Element {
    let (app, ui) = (use_app(), use_ui());
    let editing = use_signal(|| false);

    let tree = use_memo(move || build(app.library().pages().read().values()));
    let page = use_memo(move || {
        let id = ui.selected_page()?;
        app.library().pages().read().get(&id).cloned()
    });

    rsx! {
        Dropdown { index: 0, icon: "book-open", label: "Library", pinned: editing(),
            div { class: Styles::library,
                section { class: Styles::list,
                    div { class: Styles::bar,
                        h2 { class: Styles::heading, "Your Library" }
                    }
                    div { class: Styles::scroll, Tree { node: tree() } }
                }

                if let Some(page) = page() {
                    Details { key: "{page.id}", page, editing }
                } else {
                    Empty { icon: "pointer", label: "Select a page" }
                }
            }
        }
    }
}