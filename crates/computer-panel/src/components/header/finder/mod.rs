mod bar;
mod results;
mod select;

use dioxus::prelude::*;

use super::dropdown::Dropdown;
use crate::state::search::{SearchStoreExt, SearchStoreImplExt, use_search};

use bar::Bar;
use results::Results;
use select::use_select;

#[css_module("assets/style/header/finder/finder.css")]
struct Styles;

const INDEX: usize = 1;

#[component]
pub fn Finder() -> Element {
    let mut search = use_search();
    let mut active = use_context::<Signal<Option<usize>>>();
    let default_select = use_select();

    use_effect(move || {
        if search.opened()() {
            active.set(Some(INDEX));
            search.opened().set(false);
        }
    });

    let on_select = use_callback(move |target: crate::search::Target| {
        match search.on_select().take() {
            Some(callback) => {
                callback.call(target);
                active.set(None);
            }
            None => default_select.call(target),
        }
    });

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