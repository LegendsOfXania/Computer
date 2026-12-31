use computer_model::Value;
use dioxus::{core::schedule_update, prelude::*};

#[css_module("assets/style/inspector/input.css")]
struct Styles;

#[component]
pub fn Text(value: Value, multiline: bool, onchange: EventHandler<Value>) -> Element {
    let text = match value {
        Value::String(text) => text,
        _ => String::new(),
    };

    let send = use_callback(move |event: FormEvent| {
        onchange.call(Value::String(event.value()));
        schedule_update();
    });

    rsx! {
        if multiline {
            textarea {
                class: Styles::input,
                rows: 3,
                spellcheck: false,
                value: "{text}",
                onchange: send,
            }
        } else {
            input {
                class: Styles::input,
                spellcheck: false,
                value: "{text}",
                onchange: send,
            }
        }
    }
}
