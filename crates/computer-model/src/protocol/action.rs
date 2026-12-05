use serde::{Deserialize, Serialize};

use crate::{
    Entry, Value,
    id::{EntryId, PageId},
    page::Page,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Action {
    CreatePage { page: Page },

    UpdatePage { page: Page },

    DeletePage { page_id: PageId },

    CreateEntry { entry: Entry, page_id: PageId },

    UpdateEntry {
        entry_id: EntryId,
        field: String,
        values: Vec<Value>,
    },

    DeleteEntry { entry_id: EntryId },

    MoveEntry { entry_id: EntryId, page_id: PageId },

    Push,

    Batch(Vec<Action>),
}