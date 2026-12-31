use computer_model::{Field as Definition, FieldKind, FieldNode, Value};
use dioxus::prelude::*;

use super::{
    value,
    composite::{group::Group, list::List, map::Map, section::Section, variant::Variant},
    input::{number::Number, reference::Reference, text::Text, toggle::Toggle, enumeration::Enumeration},
};
use crate::components::icon::Icon;

#[css_module("/assets/style/inspector/field.css")]
struct Styles;

#[component]
pub fn Field(
    def: Vec<Definition>,
    values: Vec<Value>,
    label: String,
    onchange: EventHandler<Vec<Value>>,
) -> Element {
    let node = FieldNode::new(&def, 0);
    let (Some(field), Some(current)) = (node.value(), values.first().cloned()) else {
        return rsx! {};
    };

    let label = label.replace('_', " ");
    let optional = value::optional(field);
    let on = !optional || current != Value::Null;
    let single = move |value: Value| onchange.call(vec![value]);

    let toggle = optional.then(|| {
        let def = def.clone();

        rsx! {
            Toggle {
                value: on,
                onchange: move |on: bool| {
                    onchange.call(if on {
                        value::enabled(FieldNode::new(&def, 0))
                    } else {
                        vec![Value::Null]
                    });
                },
            }
        }
    });

    let composite = match &field.kind {
        _ if !on => None,
        FieldKind::List => Some(rsx! {
            List { label: label.clone(), def: def.clone(), values: values.clone(), onchange, {toggle.clone()} }
        }),
        FieldKind::Map => Some(rsx! {
            Map { label: label.clone(), def: def.clone(), values: values.clone(), onchange, {toggle.clone()} }
        }),
        FieldKind::Struct(_) => Some(rsx! {
            Section { title: label.clone(), actions: toggle.clone(),
                Group {
                    defs: node.children().map(|child| child.subtree().to_vec()).collect::<Vec<_>>(),
                    values: values.clone(),
                    onchange,
                }
            }
        }),
        FieldKind::Variant(_) => Some(rsx! {
            Section { title: label.clone(), actions: toggle.clone(),
                Variant { def: def.clone(), values: values.clone(), onchange }
            }
        }),
        _ => None,
    };

    if let Some(composite) = composite {
        return composite;
    }

    let (icon, input) = match &field.kind {
        FieldKind::String => (
            "pen-square",
            rsx! { Text { value: current, multiline: field.has_flag("multiline"), onchange: single } },
        ),
        FieldKind::Int | FieldKind::Float => (
            "hash",
            rsx! { Number { field: field.clone(), value: current, onchange: single } },
        ),
        FieldKind::Bool => (
            "switch",
            rsx! {
                Toggle {
                    value: current == Value::Bool(true),
                    onchange: move |on: bool| single(Value::Bool(on)),
                }
            },
        ),
        FieldKind::Enum(options) => (
            "bulletlist",
            rsx! {
                Enumeration {
                    options: options.clone(),
                    value: String::try_from(computer_model::Node::new(&values, 0)).unwrap_or_default(),
                    onchange: move |name: String| single(Value::Enum(name)),
                }
            },
        ),
        FieldKind::Reference => (
            "link",
            rsx! { Reference { value: current, onchange: single } },
        ),
        _ => ("braces", rsx! {}),
    };

    rsx! {
        div { class: Styles::field,
            div { class: Styles::head,
                Icon { name: icon }
                span { class: Styles::label, "{label}" }
                {toggle}
                if field.kind == FieldKind::Bool && on {
                    {input.clone()}
                }
            }
            if field.kind != FieldKind::Bool && on {
                {input.clone()}
            }
        }
    }
}
