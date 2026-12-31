use dioxus::prelude::*;
use dioxus_primitives::select::{
    Select, SelectItemIndicator, SelectList, SelectOption, SelectTrigger, SelectValue,
};

use crate::components::icon::Icon;

#[css_module("/assets/style/inspector/select.css")]
struct Styles;

#[component]
pub fn Enumeration(options: Vec<String>, value: String, onchange: EventHandler<String>) -> Element {
    let selected = use_memo(use_reactive!(|value| Some(value)));

    rsx! {
        Select::<String> {
            class: Styles::select,
            value: Some(selected.into()),
            on_value_change: move |value: Option<String>| {
                if let Some(value) = value {
                    onchange.call(value);
                }
            },
            SelectTrigger { class: Styles::trigger,
                SelectValue {}
                Icon { name: "chevron-down" }
            }
            SelectList { class: Styles::list,
                for (index, option) in options.into_iter().enumerate() {
                    SelectOption::<String> {
                        key: "{option}",
                        class: Styles::option,
                        index,
                        value: option.clone(),
                        text_value: "{option}",
                        "{option}"
                        SelectItemIndicator { Icon { name: "check" } }
                    }
                }
            }
        }
    }
}