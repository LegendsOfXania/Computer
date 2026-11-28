use computer_model::{EntryDefinition, Field as ModelField, Node, Value};

pub trait Taggable {
    fn tags() -> Vec<String>;
}

pub trait Entry: Sized + Taggable {
    fn fields(out: &mut Vec<ModelField>);

    fn read(node: Node<'_>) -> Result<Self, String>;

    fn write(&self, names: &mut Vec<String>, values: &mut Vec<Value>);

    #[must_use]
    fn values(&self) -> Vec<Value> {
        let mut names = vec!["name".to_owned()];
        let mut members = vec![Value::String(String::new())];

        self.write(&mut names, &mut members);

        let mut values = vec![Value::Struct(names)];
        values.append(&mut members);

        values
    }
}

pub trait RegisteredEntry: Entry {
    const KIND: &'static str;
    const ICON: &'static str;
    const COLOR: &'static str;
    const VERSION: u32;

    #[must_use]
    fn definition() -> EntryDefinition {
        let mut fields = Vec::new();

        Self::fields(&mut fields);

        EntryDefinition {
            kind: Self::KIND.into(),
            tags: Self::tags(),
            fields,
            icon: Self::ICON.into(),
            color: Self::COLOR.into(),
            version: Self::VERSION,
        }
    }
}
