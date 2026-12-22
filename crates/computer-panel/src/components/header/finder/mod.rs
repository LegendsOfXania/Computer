mod bar;
mod results;
mod select;

use dioxus::prelude::*;

use super::dropdown::Dropdown;
use crate::search::Target;
use crate::state::search::{SearchStoreExt, SearchStoreImplExt, use_search};
use bar::Bar;
use results::Results;
use select::use_select;

#[css_module("assets/style/header/finder/finder.css")]
struct Styles;

#[component]
pub fn Finder() -> Element {
    let search = use_search();
    let focused = use_signal(|| false);
    let on_select = use_select(focused);

    let pinned =
        focused() && (!search.query().read().is_empty() || search.pending().read().is_some());

    rsx! {
        Dropdown { index: 1, icon: "search", label: "Finder", pinned,
            Panel { focused, on_select }
        }
    }
}

#[component]
fn Panel(focused: Signal<bool>, on_select: EventHandler<Target>) -> Element {
    let mut search = use_search();
    let mut focused = focused;

    use_drop(move || {
        search.reset();
        focused.set(false);
    });

    rsx! {
        div {
            class: Styles::finder,
            onfocusin: move |_| focused.set(true),
            onfocusout: move |_| focused.set(false),

            Bar {}
            Results { on_select }
        }
    }
}