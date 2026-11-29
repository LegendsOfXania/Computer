use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    hash::Hash,
};

use computer_model::{Field as ModelField, FieldKind, Node, Value, id::EntryId};

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as an entry field",
    label = "this type does not implement `Field`",
    note = "use a supported type: String, bool, i8/i16/i32/i64, u8/u16/u32, f32/f64, EntryId, Vec, HashSet, HashMap, Option"
)]
pub trait Field: Sized {
    fn definition(name: &str, flags: &[(&str, &str)], out: &mut Vec<ModelField>);

    fn read(node: Option<Node<'_>>) -> Result<Self, String>;

    fn write(&self, out: &mut Vec<Value>);
}

#[doc(hidden)]
pub fn define<T: Field>(name: &str, flags: &[(&str, &str)], out: &mut Vec<ModelField>) {
    T::definition(name, flags, out);
}

#[doc(hidden)]
pub fn member<T: Field>(node: Node<'_>, key: &str) -> Result<T, String> {
    T::read(node.get(key)).map_err(|error| format!("field `{key}`: {error}"))
}

#[doc(hidden)]
pub fn define_struct(name: &str, flags: &[(&str, &str)], fields: u32, out: &mut Vec<ModelField>) {
    leaf(name, flags, FieldKind::Struct(fields), out);
}

#[doc(hidden)]
pub fn expect_struct(node: Option<Node<'_>>) -> Result<Node<'_>, String> {
    let node = present(node)?;

    match node.value() {
        Some(Value::Struct(_)) => Ok(node),
        _ => Err("expected struct".into()),
    }
}

fn leaf(name: &str, flags: &[(&str, &str)], kind: FieldKind, out: &mut Vec<ModelField>) {
    out.push(ModelField {
        name: name.into(),
        flags: flags
            .iter()
            .map(|&(key, value)| (key.into(), value.into()))
            .collect(),
        kind,
    });
}

fn present(node: Option<Node<'_>>) -> Result<Node<'_>, String> {
    node.ok_or_else(|| "missing value".into())
}

macro_rules! scalar {
    ($($ty:ty => $kind:ident, $read:expr, $write:expr;)+) => {
        $(
            impl Field for $ty {
                fn definition(
                    name: &str,
                    flags: &[(&str, &str)],
                    out: &mut Vec<ModelField>,
                ) {
                    leaf(name, flags, FieldKind::$kind, out);
                }

                fn read(node: Option<Node<'_>>) -> Result<Self, String> {
                    $read(present(node)?)
                }

                fn write(&self, out: &mut Vec<Value>) {
                    let write: fn(&Self) -> Value = $write;

                    out.push(write(self));
                }
            }
        )+
    };
}

fn read_int<T>(node: Node<'_>) -> Result<T, String>
where
    T: TryFrom<i64>,
    T::Error: std::fmt::Display,
{
    T::try_from(i64::try_from(node)?).map_err(|error| error.to_string())
}

scalar! {
    i8      => Int, read_int, |value| Value::Int(i64::from(*value));
    i16     => Int, read_int, |value| Value::Int(i64::from(*value));
    i32     => Int, read_int, |value| Value::Int(i64::from(*value));
    i64     => Int, read_int, |value| Value::Int(*value);
    u8      => Int, read_int, |value| Value::Int(i64::from(*value));
    u16     => Int, read_int, |value| Value::Int(i64::from(*value));
    u32     => Int, read_int, |value| Value::Int(i64::from(*value));

    f64     => Float, f64::try_from, |value| Value::Float(*value);
    f32     => Float, |node| {
        #[allow(clippy::cast_possible_truncation)]
        f64::try_from(node).map(|value| value as f32)
    }, |value| Value::Float(f64::from(*value));

    bool    => Bool, bool::try_from, |value| Value::Bool(*value);
    String  => String, String::try_from, |value| Value::String(value.clone());
    EntryId => Reference, EntryId::try_from, |value| Value::from(*value);
}

impl<T: Field> Field for Option<T> {
    fn definition(name: &str, flags: &[(&str, &str)], out: &mut Vec<ModelField>) {
        let mut flags = flags.to_vec();
        flags.push(("optional", "true"));

        T::definition(name, &flags, out);
    }

    fn read(node: Option<Node<'_>>) -> Result<Self, String> {
        match node {
            Some(node) if !matches!(node.value(), None | Some(Value::Null)) => {
                T::read(Some(node)).map(Some)
            }
            _ => Ok(None),
        }
    }

    fn write(&self, out: &mut Vec<Value>) {
        match self {
            Some(value) => value.write(out),
            None => out.push(Value::Null),
        }
    }
}

fn list_definition<T: Field>(name: &str, flags: &[(&str, &str)], out: &mut Vec<ModelField>) {
    leaf(name, flags, FieldKind::List, out);
    T::definition("", &[], out);
}

fn count(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

fn list_read<T: Field, C: FromIterator<T>>(node: Option<Node<'_>>) -> Result<C, String> {
    let node = present(node)?;

    match node.value() {
        Some(Value::List(_)) => node.children().map(|item| T::read(Some(item))).collect(),
        _ => Err("expected list".into()),
    }
}

fn write_list<'a, T: Field + 'a>(
    len: usize,
    items: impl Iterator<Item = &'a T>,
    out: &mut Vec<Value>,
) {
    out.push(Value::List(count(len)));

    for item in items {
        item.write(out);
    }
}

fn write_sorted<'a, T: Field + 'a>(
    len: usize,
    items: impl Iterator<Item = &'a T>,
    out: &mut Vec<Value>,
) {
    let mut chunks: Vec<_> = items.map(chunk).collect();
    chunks.sort_by(|left, right| compare_all(left, right));

    out.push(Value::List(count(len)));
    out.extend(chunks.into_iter().flatten());
}

fn chunk<T: Field>(item: &T) -> Vec<Value> {
    let mut values = Vec::new();
    item.write(&mut values);

    values
}

fn rank(value: &Value) -> u8 {
    match value {
        Value::Null => 0,
        Value::Bool(_) => 1,
        Value::Int(_) => 2,
        Value::Float(_) => 3,
        Value::String(_) => 4,
        Value::Reference(_) => 5,
        Value::Enum(_) => 6,
        Value::List(_) => 7,
        Value::Map(_) => 8,
        Value::Struct(_) => 9,
        Value::Variant(_) => 10,
    }
}

fn compare(left: &Value, right: &Value) -> Ordering {
    match (left, right) {
        (Value::Bool(left), Value::Bool(right)) => left.cmp(right),
        (Value::Int(left), Value::Int(right)) => left.cmp(right),
        (Value::Float(left), Value::Float(right)) => left.total_cmp(right),
        (Value::String(left), Value::String(right))
        | (Value::Reference(left), Value::Reference(right))
        | (Value::Enum(left), Value::Enum(right)) => left.cmp(right),
        (Value::List(left), Value::List(right)) | (Value::Map(left), Value::Map(right)) => {
            left.cmp(right)
        }
        (Value::Struct(left), Value::Struct(right)) => left.cmp(right),
        (Value::Variant(left), Value::Variant(right)) => left.cmp(right),
        _ => rank(left).cmp(&rank(right)),
    }
}

fn compare_all(left: &[Value], right: &[Value]) -> Ordering {
    left.iter()
        .zip(right)
        .map(|(left, right)| compare(left, right))
        .find(|ordering| ordering.is_ne())
        .unwrap_or_else(|| left.len().cmp(&right.len()))
}

macro_rules! list_field {
    ($collection:ident, $write:ident $(, $bound:path)*) => {
        impl<T: Field $(+ $bound)*> Field for $collection<T> {
            fn definition(
                name: &str,
                flags: &[(&str, &str)],
                out: &mut Vec<ModelField>,
            ) {
                list_definition::<T>(name, flags, out);
            }

            fn read(node: Option<Node<'_>>) -> Result<Self, String> {
                list_read(node)
            }

            fn write(&self, out: &mut Vec<Value>) {
                $write(self.len(), self.iter(), out);
            }
        }
    };
}

list_field!(Vec, write_list);
list_field!(HashSet, write_sorted, Eq, Hash);

impl<K: Field + Eq + Hash, V: Field> Field for HashMap<K, V> {
    fn definition(name: &str, flags: &[(&str, &str)], out: &mut Vec<ModelField>) {
        leaf(name, flags, FieldKind::Map, out);
        K::definition("", &[], out);
        V::definition("", &[], out);
    }

    fn read(node: Option<Node<'_>>) -> Result<Self, String> {
        let node = present(node)?;

        match node.value() {
            Some(Value::Map(_)) => node
                .pairs()
                .map(|(key, value)| Ok((K::read(Some(key))?, V::read(Some(value))?)))
                .collect(),
            _ => Err("expected map".into()),
        }
    }

    fn write(&self, out: &mut Vec<Value>) {
        let mut pairs: Vec<_> = self
            .iter()
            .map(|(key, value)| (chunk(key), chunk(value)))
            .collect();
        pairs.sort_by(|(left, _), (right, _)| compare_all(left, right));

        out.push(Value::Map(count(self.len())));

        for (key, value) in pairs {
            out.extend(key);
            out.extend(value);
        }
    }
}