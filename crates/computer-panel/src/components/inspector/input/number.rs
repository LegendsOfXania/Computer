use computer_model::{Field, FieldKind, Value};
use dioxus::{core::schedule_update, prelude::*};

#[css_module("assets/style/inspector/input.css")]
struct Styles;

#[component]
pub fn Number(field: Field, value: Value, onchange: EventHandler<Value>) -> Element {
    let integer = field.kind == FieldKind::Int;
    let text = match value {
        Value::Int(number) => number.to_string(),
        Value::Float(number) => number.to_string(),
        _ => String::new(),
    };

    rsx! {
        input {
            class: Styles::input,
            r#type: "number",
            step: if integer { "1" } else { "any" },
            min: field.flag("min"),
            max: field.flag("max"),
            value: "{text}",
            onchange: move |event: FormEvent| {
                let text = event.value();
                let number = if integer {
                    text.parse::<i64>().ok().map(|number| {
                        let number = field.bound("min").map_or(number, |min| number.max(min));
                        Value::Int(field.bound("max").map_or(number, |max| number.min(max)))
                    })
                } else {
                    text.parse::<f64>().ok().filter(|number| number.is_finite()).map(|number| {
                        let number = field.bound("min").map_or(number, |min| number.max(min));
                        Value::Float(field.bound("max").map_or(number, |max| number.min(max)))
                    })
                };

                if let Some(number) = number {
                    onchange.call(number);
                }
                schedule_update();
            },
        }
    }
}
