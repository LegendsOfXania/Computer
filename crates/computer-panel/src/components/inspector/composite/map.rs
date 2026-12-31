use computer_model::{Field as Definition, FieldNode, Node, Value};
use dioxus::prelude::*;

use super::section::Section;
use crate::components::inspector::{value, field::Field};
use crate::components::icon::Icon;

#[css_module("/assets/style/inspector/button.css")]
struct Styles;

type Pair = [Vec<Value>; 2];

fn map(pairs: Vec<Pair>) -> Vec<Value> {
    let count = u32::try_from(pairs.len()).unwrap_or(u32::MAX);
    value::joined(Value::Map(count), pairs.into_iter().flatten())
}

#[component]
pub fn Map(
    label: String,
    def: Vec<Definition>,
    values: Vec<Value>,
    onchange: EventHandler<Vec<Value>>,
    children: Element,
) -> Element {
    let mut parts = FieldNode::new(&def, 0).children();
    let (Some(key), Some(val)) = (parts.next(), parts.next()) else {
        return rsx! {};
    };
    let (key_def, value_def) = (key.subtree().to_vec(), val.subtree().to_vec());

    let pairs: Vec<Pair> = Node::new(&values, 0)
        .pairs()
        .map(|(key, value)| [key.subtree().to_vec(), value.subtree().to_vec()])
        .collect();

    let add = {
        let pairs = pairs.clone();
        let template = [value::filled(key, None), value::filled(val, None)];

        move |_| {
            let mut next = pairs.clone();
            next.push(template.clone());
            onchange.call(map(next));
        }
    };

    let rows = pairs.iter().enumerate().map(|(index, pair)| {
        let all = pairs.clone();
        let (keys, items) = (pairs.clone(), pairs.clone());

        rsx! {
            Section {
                key: "{index}",
                title: "{label} #{index + 1}",
                actions: rsx! {
                    button {
                        class: Styles::button,
                        r#type: "button",
                        title: "Remove",
                        onclick: move |_| {
                            let mut next = all.clone();
                            if index < next.len() {
                                next.remove(index);
                                onchange.call(map(next));
                            }
                        },
                        Icon { name: "close" }
                    }
                },

                Field {
                    label: "key",
                    def: key_def.clone(),
                    values: pair[0].clone(),
                    onchange: move |subtree| {
                        let mut next = keys.clone();
                        if let Some(pair) = next.get_mut(index) {
                            pair[0] = subtree;
                            onchange.call(map(next));
                        }
                    },
                }
                Field {
                    label: "value",
                    def: value_def.clone(),
                    values: pair[1].clone(),
                    onchange: move |subtree| {
                        let mut next = items.clone();
                        if let Some(pair) = next.get_mut(index) {
                            pair[1] = subtree;
                            onchange.call(map(next));
                        }
                    },
                }
            }
        }
    });

    rsx! {
        Section {
            title: label.clone(),
            count: pairs.len(),
            actions: rsx! {
                {children}
                button { class: Styles::button, r#type: "button", title: "Add", onclick: add,
                    Icon { name: "plus" }
                }
            },
            {rows}
        }
    }
}
