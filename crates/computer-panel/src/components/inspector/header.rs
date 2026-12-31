
use computer_model::{Entry, EntryDefinition};
use dioxus::prelude::*;

use crate::components::icon::Icon;

#[css_module("/assets/style/inspector/header.css")]
struct Styles;

#[component]
pub fn Header(entry: Entry, definition: Option<EntryDefinition>) -> Element {
    let (icon, color) = definition.map_or_else(
        || ("circle".to_owned(), String::new()),
        |definition| (definition.icon, definition.color),
    );

    rsx! {
        header { class: Styles::header, style: "--color: {color};",

            span { class: Styles::icon,
                Icon {
                    name: icon,
                    size: "1.75em",
                }
            }

            section { class: Styles::content,

                h2 { class: Styles::name,
                    "{entry.label()}"
                }

                code { class: Styles::meta,
                    span {
                        class: Styles::kind,
                        "{entry.kind} "
                    }
                    "{entry.id}"
                }
            }
        }
    }
}
