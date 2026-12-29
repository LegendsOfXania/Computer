use dioxus::prelude::*;
use dioxus_primitives::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

use crate::{
    components::{header::empty::Empty, icon::Icon},
    search::{Category, Item, Target, extension, index, search},
    state::{
        app::{AppStoreExt, use_app},
        search::{SearchStoreExt, SearchStoreImplExt, use_search},
    },
};

#[css_module("assets/style/header/finder/results.css")]
struct Styles;

#[component]
pub fn Results(on_select: EventHandler<Target>) -> Element {
    let app = use_app();
    let state = use_search();

    let items = use_memo(move || index(&app.library().read(), &app.registry().read()));
    let results = use_memo(move || {
        let query = format!(
            "{} {}",
            state.prefix().read(),
            state.query().read()
        );

        search(
            &items.read(),
            &query,
            state.pending().read().as_ref(),
        )
    });

    rsx! {
        div { class: Styles::results,
            if results.read().is_empty() {
                Empty { icon: "inbox", label: "No results" }
            }
            for (category, items) in results() {
                Section { key: "{category.name()}", category, items, on_select }
            }
        }
    }
}

#[component]
fn Section(category: Category, items: Vec<Item>, on_select: EventHandler<Target>) -> Element {
    let mut search = use_search();
    let open = !search.collapsed().read().contains(&category);

    rsx! {
        Collapsible {
            open: Some(open),
            on_open_change: move |_| search.toggle_category(category),

            CollapsibleTrigger {
                class: Styles::title,
                onmousedown: move |event: MouseEvent| event.prevent_default(),

                span { class: Styles::chevron, Icon { name: "chevron-right" } }
                "{category.name()}"
            }

            CollapsibleContent {
                for (at , item) in items.into_iter().enumerate() {
                    Row { key: "{at}", item, on_select }
                }
            }
        }
    }
}

#[component]
fn Row(item: Item, on_select: EventHandler<Target>) -> Element {
    let app = use_app();
    let registry = app.registry();
    let registry = registry.read();

    let (icon, color) = match &item.target {
        Target::NewPage(kind) | Target::Page(_, kind) => (kind.icon(), ""),
        Target::NewEntry(_) | Target::Entry(_) => registry
            .get(&item.kind)
            .map_or(("circle", ""), |definition| {
                (definition.icon.as_str(), definition.color.as_str())
            }),
    };

    let (hint, meta) = match &item.target {
        Target::Entry(_) => (item.kind.as_str(), item.page.as_str()),
        Target::NewEntry(_) => ("", extension(&item.kind)),
        Target::Page(..) => (item.chapter.as_str(), ""),
        Target::NewPage(_) => ("", ""),
    };

    let target = item.target.clone();

    rsx! {
        button {
            class: Styles::row,
            style: if !color.is_empty() { "--color: {color};" },
            onmousedown: move |event| event.prevent_default(),
            onclick: move |_| on_select.call(target.clone()),

            span { class: Styles::icon, Icon { name: icon } }
            span { class: Styles::label, "{item.label}" }
            if !hint.is_empty() {
                span { class: Styles::hint, "{hint}" }
            }
            if !meta.is_empty() {
                span { class: Styles::meta, "{meta}" }
            }
        }
    }
}
