use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::{
    Entry,
    id::{EntryId, PageId},
    page::Page,
    protocol::{action::Action, error},
};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "store", derive(dioxus_stores::Store))]
pub struct Library {
    pub pages: IndexMap<PageId, Page>,
    pub entries: IndexMap<EntryId, Entry>,
}

impl Library {
    pub fn pages_of(&self, entry: EntryId) -> impl Iterator<Item = &Page> {
        self.pages
            .values()
            .filter(move |page| page.entries.contains(&entry))
    }

    #[must_use]
    pub fn page_of(&self, entry: EntryId) -> Option<&Page> {
        self.pages_of(entry).next()
    }

    pub fn apply(&mut self, action: &Action) -> Result<Vec<PageId>, String> {
        match action {
            Action::CreatePage { page } => {
                if self.pages.contains_key(&page.id) {
                    return Err(error::PAGE_EXISTS.into());
                }

                let page = Page {
                    entries: Vec::new(),
                    ..page.clone()
                };

                let id = page.id;

                self.pages.insert(id, page);

                Ok(vec![id])
            }

            Action::UpdatePage { page } => {
                let existing = self
                    .pages
                    .get_mut(&page.id)
                    .ok_or_else(|| error::PAGE_NOT_FOUND.to_string())?;

                existing.name.clone_from(&page.name);
                existing.kind = page.kind;
                existing.priority = page.priority;
                existing.chapter.clone_from(&page.chapter);

                Ok(vec![page.id])
            }

            Action::DeletePage { page_id } => {
                let page = self
                    .pages
                    .shift_remove(page_id)
                    .ok_or_else(|| error::PAGE_NOT_FOUND.to_string())?;

                for entry_id in &page.entries {
                    self.entries.shift_remove(entry_id);
                }

                Ok(vec![*page_id])
            }

            Action::CreateEntry { entry, page_id } => {
                let id = entry.id();

                if self.entries.contains_key(&id) {
                    return Err(error::ENTRY_EXISTS.into());
                }

                let page = self
                    .pages
                    .get_mut(page_id)
                    .ok_or_else(|| error::PAGE_NOT_FOUND.to_string())?;

                if !page.entries.contains(&id) {
                    page.entries.push(id);
                }

                self.entries.insert(id, entry.clone());

                Ok(vec![*page_id])
            }

            Action::UpdateEntry {
                entry_id,
                field,
                values,
            } => {
                let entry = self
                    .entries
                    .get_mut(entry_id)
                    .ok_or_else(|| error::ENTRY_NOT_FOUND.to_string())?;

                if !entry.set(field, values.iter().cloned()) {
                    return Err(error::FIELD_INVALID.into());
                }

                Ok(self.pages_of(*entry_id).map(|page| page.id).collect())
            }

            Action::DeleteEntry { entry_id } => {
                self.entries
                    .shift_remove(entry_id)
                    .ok_or_else(|| error::ENTRY_NOT_FOUND.to_string())?;

                Ok(self.detach(*entry_id))
            }

            Action::MoveEntry { entry_id, page_id } => {
                if !self.entries.contains_key(entry_id) {
                    return Err(error::ENTRY_NOT_FOUND.into());
                }

                if !self.pages.contains_key(page_id) {
                    return Err(error::PAGE_NOT_FOUND.into());
                }

                let mut touched = self.detach(*entry_id);

                if let Some(page) = self.pages.get_mut(page_id) {
                    page.entries.push(*entry_id);
                }

                if !touched.contains(page_id) {
                    touched.push(*page_id);
                }

                Ok(touched)
            }

            Action::Push => Ok(Vec::new()),

            Action::Batch(actions) => {
                let mut next = self.clone();
                let mut touched = Vec::new();

                for action in actions {
                    for id in next.apply(action)? {
                        if !touched.contains(&id) {
                            touched.push(id);
                        }
                    }
                }

                *self = next;

                Ok(touched)
            }
        }
    }

    fn detach(&mut self, entry: EntryId) -> Vec<PageId> {
        let mut touched = Vec::new();

        for page in self.pages.values_mut() {
            if page.entries.contains(&entry) {
                page.entries.retain(|id| *id != entry);
                touched.push(page.id);
            }
        }

        touched
    }
}