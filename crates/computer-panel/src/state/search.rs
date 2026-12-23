use computer_model::EntryDefinition;
use dioxus::prelude::*;

use crate::search::Category;

#[derive(Default, Store)]
pub struct Search {
    pub query: String,
    pub pending: Option<EntryDefinition>,
    pub collapsed: Vec<Category>,
}

#[store(pub(crate))]
impl<Lens> Store<Search, Lens> {
    pub fn reset(&mut self) {
        self.query().set(String::new());
        self.pending().set(None);
    }

    pub fn choose_page_for(&mut self, definition: EntryDefinition) {
        self.query().set(String::new());
        self.pending().set(Some(definition));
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
