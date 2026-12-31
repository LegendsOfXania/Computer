use dioxus::prelude::*;
use dioxus_primitives::switch::{Switch, SwitchThumb};

#[css_module("/assets/style/inspector/toggle.css")]
struct Styles;

#[component]
pub fn Toggle(value: bool, onchange: EventHandler<bool>) -> Element {
    let checked = use_memo(use_reactive!(|value| Some(value)));

    rsx! {
        Switch {
            class: Styles::switch,
            checked,
            on_checked_change: move |value| onchange.call(value),
            SwitchThumb { class: Styles::thumb }
        }
    }
}