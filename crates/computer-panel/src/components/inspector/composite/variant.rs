use computer_model::{Field as Definition, FieldNode, Node, Value};
use dioxus::prelude::*;

use super::group::Group;
use crate::components::inspector::{value, input::enumeration::Enumeration};

#[component]
pub fn Variant(
    def: Vec<Definition>,
    values: Vec<Value>,
    onchange: EventHandler<Vec<Value>>,
) -> Element {
    let Some(Value::Variant((current, _))) = values.first() else {
        return rsx! {};
    };

    let node = FieldNode::new(&def, 0);
    let options: Vec<String> = node.cases().map(|(name, _)| name.to_owned()).collect();
    let defs: Vec<Vec<Definition>> = node
        .cases()
        .filter(|(name, _)| name == current)
        .flat_map(|(_, fields)| fields)
        .map(|field| field.subtree().to_vec())
        .collect();

    rsx! {
        Enumeration {
            options,
            value: current.clone(),
            onchange: move |case: String| {
                let picked = [Value::Variant((case, Vec::new()))];
                onchange.call(value::filled(FieldNode::new(&def, 0), Some(Node::new(&picked, 0))));
            },
        }

        Group { defs, values: values.clone(), onchange }
    }
}
