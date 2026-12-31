use computer_model::{Value, id::EntryId, library::LibraryStoreExt};
use dioxus::prelude::*;

use crate::{
    components::icon::Icon,
    search::Target,
    state::{
        app::{AppStoreExt, use_app},
        search::{SearchStoreImplExt, use_search},
    },
};

#[css_module("/assets/style/inspector/reference.css")]
struct Styles;

#[component]
pub fn Reference(value: Value, onchange: EventHandler<Value>) -> Element {
    let (app, mut search) = (use_app(), use_search());

    let id = match value {
        Value::Reference(id) => Some(EntryId::from(id.as_str())),
        _ => None,
    };
    let entry = id.and_then(|id| app.library().entries().read().get(&id).cloned());

    let (icon, color, label) = match (&entry, id) {
        (Some(entry), _) => {
            let (icon, color) = app.registry().read().get(&entry.kind).map_or_else(
                || ("circle".to_owned(), String::new()),
                |definition| (definition.icon.clone(), definition.color.clone()),
            );
            (icon, color, entry.label().to_owned())
        }
        (None, Some(id)) => (
            "warning-diamond".to_owned(),
            String::new(),
            format!("Missing {id}"),
        ),
        (None, None) => (
            "search".to_owned(),
            String::new(),
            "Select an entry".to_owned(),
        ),
    };

    rsx! {
        button {
            class: Styles::reference,
            style: if !color.is_empty() { "--color: {color};" },
            r#type: "button",
            onclick: move |_| {
                search.open("!ee", move |target| {
                    if let Target::Entry(id) = target {
                        onchange.call(Value::from(id));
                    }
                });
            },
            Icon { name: icon }
            span { "{label}" }
        }
    }
}