mod bar;
mod results;
mod select;

use dioxus::prelude::*;

use super::dropdown::Dropdown;
use crate::state::search::{SearchStoreImplExt, use_search};
use bar::Bar;
use results::Results;
use select::use_select;

#[css_module("assets/style/header/finder/finder.css")]
struct Styles;

const INDEX: usize = 1;

#[component]
pub fn Finder() -> Element {
    let mut search = use_search();
    let active = use_context::<Signal<Option<usize>>>();
    let on_select = use_select();

    use_effect(move || {
        if active() != Some(INDEX) {
            search.reset();
        }
    });

    rsx! {
        Dropdown { index: INDEX, icon: "search", label: "Finder",
            div { class: Styles::finder,
                Bar {}
                Results { on_select }
            }
        }
    }
}

//todo: keyboard nav