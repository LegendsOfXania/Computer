use std::ops::Range;

use computer_model::{Field, FieldKind, FieldNode, Node, Value};

pub fn filled(def: FieldNode, value: Option<Node>) -> Vec<Value> {
    let mut out = Vec::new();
    fill(def, value, &mut out);
    out
}

pub fn enabled(def: FieldNode) -> Vec<Value> {
    let mut out = Vec::new();
    body(def, None, &mut out);
    out
}

pub fn optional(field: &Field) -> bool {
    field.has_flag("optional") && field.kind != FieldKind::Reference
}

pub fn spliced(values: &[Value], range: Range<usize>, subtree: Vec<Value>) -> Vec<Value> {
    let mut next = values.to_vec();
    next.splice(range, subtree);
    next
}

pub fn joined(head: Value, children: impl IntoIterator<Item = Vec<Value>>) -> Vec<Value> {
    std::iter::once(head)
        .chain(children.into_iter().flatten())
        .collect()
}

fn fill(def: FieldNode, value: Option<Node>, out: &mut Vec<Value>) {
    let unset = matches!(
        value.and_then(|node| node.value()),
        None | Some(Value::Null)
    );

    if unset && def.value().is_some_and(optional) {
        out.push(Value::Null);
    } else {
        body(def, value, out);
    }
}

fn body(def: FieldNode, value: Option<Node>, out: &mut Vec<Value>) {
    let Some(field) = def.value() else {
        return out.push(Value::Null);
    };
    let current = value.and_then(|node| node.value());

    match &field.kind {
        FieldKind::String => out.push(match current {
            Some(value @ Value::String(_)) => value.clone(),
            _ => Value::String(String::new()),
        }),
        FieldKind::Int => out.push(match current {
            Some(value @ Value::Int(_)) => value.clone(),
            _ => Value::Int(0),
        }),
        FieldKind::Float => out.push(match current {
            Some(value @ Value::Float(_)) => value.clone(),
            _ => Value::Float(0.0),
        }),
        FieldKind::Bool => out.push(match current {
            Some(value @ Value::Bool(_)) => value.clone(),
            _ => Value::Bool(false),
        }),
        FieldKind::Reference => out.push(match current {
            Some(value @ Value::Reference(_)) => value.clone(),
            _ => Value::Null,
        }),
        FieldKind::Enum(options) => out.push(Value::Enum(match current {
            Some(Value::Enum(name)) if options.contains(name) => name.clone(),
            _ => options.first().cloned().unwrap_or_default(),
        })),
        FieldKind::List | FieldKind::Map => {
            let parts: Vec<_> = def.children().collect();
            let items: Vec<_> = match (&field.kind, current) {
                (FieldKind::List, Some(Value::List(_))) | (FieldKind::Map, Some(Value::Map(_))) => {
                    value.map_or_default(|node| node.children().collect())
                }
                _ => Vec::new(),
            };
            let count = u32::try_from(items.len() / parts.len().max(1)).unwrap_or(u32::MAX);

            out.push(if field.kind == FieldKind::List {
                Value::List(count)
            } else {
                Value::Map(count)
            });

            for (item, part) in items.into_iter().zip(parts.into_iter().cycle()) {
                fill(part, Some(item), out);
            }
        }
        FieldKind::Struct(_) => {
            let fields: Vec<_> = def.children().collect();
            out.push(Value::Struct(names(&fields)));
            members(fields, value, out);
        }
        FieldKind::Variant(_) => {
            let chosen = match current {
                Some(Value::Variant((case, _))) => Some(case.as_str()),
                _ => None,
            };
            let case = def
                .cases()
                .find(|(name, _)| Some(*name) == chosen)
                .or_else(|| def.cases().next());

            match case {
                Some((name, fields)) => {
                    out.push(Value::Variant((name.to_owned(), names(&fields))));
                    members(fields, value, out);
                }
                None => out.push(Value::Null),
            }
        }
    }
}

fn names(fields: &[FieldNode]) -> Vec<String> {
    fields
        .iter()
        .filter_map(|node| node.value())
        .map(|field| field.name.clone())
        .collect()
}

fn members(fields: Vec<FieldNode>, value: Option<Node>, out: &mut Vec<Value>) {
    for def in fields {
        let current = def
            .value()
            .and_then(|field| value.and_then(|node| node.get(&field.name)));

        fill(def, current, out);
    }
}
