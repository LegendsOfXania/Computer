use computer_model::{Field as Definition, FieldNode, Node, Value};
use dioxus::prelude::*;

use super::section::Section;
use crate::components::inspector::{value, field::Field};
use crate::components::icon::Icon;

#[css_module("/assets/style/inspector/button.css")]
struct Styles;

fn list(items: Vec<Vec<Value>>) -> Vec<Value> {
    let count = u32::try_from(items.len()).unwrap_or(u32::MAX);
    value::joined(Value::List(count), items)
}

#[component]
pub fn List(
    label: String,
    def: Vec<Definition>,
    values: Vec<Value>,
    onchange: EventHandler<Vec<Value>>,
    children: Element,
) -> Element {
    let Some(inner) = FieldNode::new(&def, 0).children().next() else {
        return rsx! {};
    };
    let inner_def = inner.subtree().to_vec();

    let items: Vec<Vec<Value>> = Node::new(&values, 0)
        .children()
        .map(|item| item.subtree().to_vec())
        .collect();

    let add = {
        let (items, template) = (items.clone(), value::filled(inner, None));

        move |_| {
            let mut next = items.clone();
            next.push(template.clone());
            onchange.call(list(next));
        }
    };

    let rows = items.iter().enumerate().map(|(index, item)| {
        let (duplicated, removed, edited) = (items.clone(), items.clone(), items.clone());

        rsx! {
            Section {
                key: "{index}",
                title: "{label} #{index + 1}",
                actions: rsx! {
                    button {
                        class: Styles::button,
                        r#type: "button",
                        title: "Duplicate",
                        onclick: move |_| {
                            let mut next = duplicated.clone();
                            if let Some(item) = next.get(index).cloned() {
                                next.insert(index + 1, item);
                                onchange.call(list(next));
                            }
                        },
                        Icon { name: "copy" }
                    }
                    button {
                        class: Styles::button,
                        r#type: "button",
                        title: "Remove",
                        onclick: move |_| {
                            let mut next = removed.clone();
                            if index < next.len() {
                                next.remove(index);
                                onchange.call(list(next));
                            }
                        },
                        Icon { name: "close" }
                    }
                },

                Field {
                    label: "value",
                    def: inner_def.clone(),
                    values: item.clone(),
                    onchange: move |subtree| {
                        let mut next = edited.clone();
                        if let Some(slot) = next.get_mut(index) {
                            *slot = subtree;
                            onchange.call(list(next));
                        }
                    },
                }
            }
        }
    });

    rsx! {
        Section {
            title: label.clone(),
            count: items.len(),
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
