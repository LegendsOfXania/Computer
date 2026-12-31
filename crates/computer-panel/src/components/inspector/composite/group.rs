use computer_model::{Field as Definition, Node, Value};
use dioxus::prelude::*;

use crate::components::inspector::{value, field::Field};

#[component]
pub fn Group(
    defs: Vec<Vec<Definition>>,
    values: Vec<Value>,
    onchange: EventHandler<Vec<Value>>,
) -> Element {
    let children = Node::new(&values, 0).children();

    let rows = defs.into_iter().zip(children).map(|(def, child)| {
        let name = def.first().map_or_default(|field| field.name.clone());
        let range = child.index()..child.end();
        let all = values.clone();

        rsx! {
            Field {
                key: "{name}",
                label: name.clone(),
                def,
                values: child.subtree().to_vec(),
                onchange: move |subtree| onchange.call(value::spliced(&all, range.clone(), subtree)),
            }
        }
    });

    rsx! {
        {rows}
    }
}
