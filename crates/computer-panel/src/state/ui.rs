use computer_model::id::{EntryId, PageId};
use dioxus::prelude::*;

use crate::state::app::{App, AppStoreExt};

#[derive(Default, Store)]
pub struct Ui {
    page: Option<PageId>,
    entry: Option<EntryId>,
}

#[store(pub(crate))]
impl<Lens> Store<Ui, Lens> {
    pub fn selected_page(&self) -> Option<PageId> {
        *self.page().read()
    }

    pub fn selected_entry(&self) -> Option<EntryId> {
        *self.entry().read()
    }

    pub fn select_page_and_clear_entry(&mut self, page: Option<PageId>) {
        self.page().set(page);
        self.entry().set(None);
    }

    pub fn select_entry_and_sync_page(&mut self, app: ReadStore<App>, entry: Option<EntryId>) {
        let page = entry.and_then(|entry| app.library().read().page_of(entry).map(|page| page.id));

        if let Some(page) = page
            && self.selected_page() != Some(page)
        {
            self.page().set(Some(page));
        }

        self.entry().set(entry);

        //todo: find a way to sync the cam too when selecting a node
    }
}

pub fn use_ui() -> Store<Ui> {
    use_context()
}
