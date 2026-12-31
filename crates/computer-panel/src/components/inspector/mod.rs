mod composite;
mod input;
mod field;
mod header;
mod value;

use computer_model::library::LibraryStoreExt;
use dioxus::prelude::*;

use crate::{
    components::action::use_actions,
    state::{
        app::{AppStoreExt, use_app},
        ui::{UiStoreImplExt, use_ui},
    },
};

use field::Field;
use header::Header;

#[css_module("assets/style/inspector/inspector.css")]
struct Styles;

#[component]
pub fn Inspector() -> Element {
    let (app, ui, actions) = (use_app(), use_ui(), use_actions());
    let Some(id) = ui.selected_entry() else {
        return rsx! {};
    };
    let Some(entry) = app.library().entries().read().get(&id).cloned() else {
        return rsx! {};
    };
    let definition = app.registry().read().get(&entry.kind).cloned();

    rsx! {
        aside { class: Styles::inspector,
            Header { entry: entry.clone(), definition: definition.clone() }

            div { class: Styles::fields,
                if let Some(definition) = definition {
                    for node in definition.members() {
                        if let Some(field) = node.value() {
                            Field {
                                key: "{id}-{field.name}",
                                def: node.subtree().to_vec(),
                                values: value::filled(node, entry.get(&field.name)),
                                label: field.name.clone(),
                                onchange: {
                                    let name = field.name.clone();
                                    move |values| {
                                        spawn(actions.edit_field(id, name.clone(), values));
                                    }
                                },
                            }
                        }
                    }
                } else {
                    p { class: Styles::unknown, "Unknown kind: {entry.kind}" }
                }
            }
        }
    }
}
