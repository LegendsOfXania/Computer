use computer_model::EntryDefinition;
use dioxus::prelude::*;

use crate::search::{Category, Target};

#[derive(Default, Store)]
pub struct Search {
    pub opened: bool,
    pub query: String,
    pub prefix: String,
    pub pending: Option<EntryDefinition>,
    pub on_select: Option<Callback<Target>>,
    pub collapsed: Vec<Category>,
}

#[store(pub(crate))]
impl<Lens> Store<Search, Lens> {
    pub fn open(
        &mut self,
        prefix: impl Into<String>,
        on_select: impl Fn(Target) + 'static,
    ) {
        self.reset();
        self.prefix().set(prefix.into());
        self.on_select().set(Some(Callback::new(on_select)));
        self.opened().set(true);
    }

    pub fn reset(&mut self) {
        self.query().set(String::new());
        self.prefix().set(String::new());
        self.pending().set(None);
        self.on_select().set(None);
    }

    pub fn choose_page_for(&mut self, definition: EntryDefinition) {
        self.query().set(String::new());
        self.pending().set(Some(definition));
        self.on_select().set(None);
    }

    pub fn toggle_category(&mut self, category: Category) {
        let mut collapsed = self.collapsed();
        let mut collapsed = collapsed.write();

        match collapsed.iter().position(|other| *other == category) {
            Some(at) => _ = collapsed.remove(at),
            None => collapsed.push(category),
        }
    }
}

pub fn use_search() -> Store<Search> {
    use_context()
}
