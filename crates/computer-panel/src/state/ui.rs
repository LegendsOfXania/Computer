use dioxus::prelude::Store;
use computer_model::id::{EntryId, PageId};

#[derive(Default, Store)]
struct Ui {
    pub page: Option<PageId>,
    pub entry: Option<EntryId>
}