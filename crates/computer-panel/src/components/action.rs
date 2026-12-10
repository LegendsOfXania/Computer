
use computer_model::{
    Entry, EntryDefinition, Value,
    id::{EntryId, PageId},
    library::LibraryStoreExt,
    page::{Page, PageKind},
    protocol::action::Action,
};
use dioxus::{logger::tracing::warn, prelude::*};
use dioxus_stores::{ReadStore, Store};

use crate::{
    net::client::{Client, use_client},
    state::{
        app::{App, AppStoreExt, use_app},
        ui::{Ui, UiStoreImplExt, use_ui},
    },
};

#[derive(Clone, Copy)]
pub struct Actions {
    client: Client,
    app: ReadStore<App>,
    ui: Store<Ui>,
}

fn field_updates(old: &Entry, new: &Entry) -> Vec<Action> {
    let Some(Value::Struct(names)) = new.values.first() else {
        return Vec::new();
    };

    names
        .iter()
        .filter_map(|name| {
            let (before, after) = (old.get(name)?, new.get(name)?);

            (before.subtree() != after.subtree()).then(|| Action::UpdateEntry {
                entry_id: new.id(),
                field: name.clone(),
                values: after.subtree().to_vec(),
            })
        })
        .collect()
}

fn link_duplicate(entry: &Entry, source: EntryId, duplicate: EntryId) -> Option<Entry> {
    let (source, duplicate) = (Value::from(source), Value::from(duplicate));
    let mut lists = Vec::new();
    let mut pending = vec![entry.root()];

    while let Some(node) = pending.pop() {
        if matches!(node.value(), Some(Value::List(_))) {
            let has = |value: &Value| node.children().any(|item| item.value() == Some(value));

            if has(&source) && !has(&duplicate) {
                lists.push(node.index());
            }
        }

        pending.extend(node.children());
    }

    if lists.is_empty() {
        return None;
    }

    lists.sort_unstable_by(|a, b| b.cmp(a));

    let mut entry = entry.clone();

    for at in lists {
        entry.insert(at, [duplicate.clone()]);
    }

    Some(entry)
}

fn fail(title: &'static str, error: &str) {
    // TODO: toast.error(tid!(title), te!(error).unwrap_or(error))
    warn!("{title}: {error}");
}

impl Actions {
    async fn run(self, title: &'static str, action: Action) -> bool {
        match self.client.request(action).await {
            Ok(()) => true,
            Err(error) => {
                fail(title, &error);
                false
            }
        }
    }

    pub async fn push(self) {
        match self.client.request(Action::Push).await {
            Ok(()) => {
                // TODO: toast.success(tid!("toast-push-succes"))
            }
            Err(error) => fail("toast-push-failed", &error),
        }
    }

    pub async fn create_page(self, name: String, kind: PageKind) -> Option<PageId> {
        let page = match Page::new(name, kind) {
            Ok(page) => page,
            Err(error) => {
                fail("toast-create-page-failed", &error);
                return None;
            }
        };

        let id = page.id;

        self.run("toast-create-page-failed", Action::CreatePage { page })
            .await
            .then_some(id)
    }

    pub async fn edit_page(self, id: PageId, change: impl FnOnce(&mut Page)) {
        let Some(mut page) = self.app.library().pages().read().get(&id).cloned() else {
            return;
        };

        change(&mut page);

        self.run("toast-edit-page-failed", Action::UpdatePage { page })
            .await;
    }

    pub async fn delete_page(self, id: PageId) {
        // TODO: confirm before deleting the page inside of the component, not the action

        // TODO: use the page order of the library tree instead of the priority only
        let next = {
            let mut pages: Vec<_> = self
                .app
                .library()
                .pages()
                .read()
                .values()
                .map(|page| (page.priority, page.id))
                .collect();

            pages.sort_by_key(|(priority, _)| *priority);

            pages
                .iter()
                .position(|(_, page)| *page == id)
                .and_then(|index| {
                    pages.get(index + 1).or_else(|| {
                        index
                            .checked_sub(1)
                            .and_then(|previous| pages.get(previous))
                    })
                })
                .map(|(_, page)| *page)
        };

        let deleted = self
            .run("toast-delete-page-failed", Action::DeletePage { page_id: id })
            .await;

        let mut ui = self.ui;

        if deleted && ui.selected_page() == Some(id) {
            ui.select_page_and_clear_entry(next);
        }
    }

    pub async fn create_entry(
        self,
        definition: &EntryDefinition,
        page_id: PageId,
    ) -> Option<EntryId> {
        let entry = match Entry::try_from(definition) {
            Ok(entry) => entry,
            Err(error) => {
                fail("toast-create-entry-failed", &error);
                return None;
            }
        };

        let id = entry.id();

        self.run(
            "toast-create-entry-failed",
            Action::CreateEntry { entry, page_id },
        )
            .await
            .then_some(id)
    }

    pub async fn edit_field(self, entry_id: EntryId, field: String, values: Vec<Value>) -> bool {
        self.run(
            "toast-edit-entry-failed",
            Action::UpdateEntry {
                entry_id,
                field,
                values,
            },
        )
            .await
    }

    pub async fn delete_entry(self, id: EntryId) {
        // TODO: confirm(tid!("inspector-delete-confirm"))

        let deleted = self
            .run("toast-delete-entry-failed", Action::DeleteEntry { entry_id: id })
            .await;

        let mut ui = self.ui;

        if deleted && ui.selected_entry() == Some(id) {
            ui.select_entry_and_sync_page(self.app, None);
        }
    }

    pub async fn move_entry(self, entry_id: EntryId, page_id: PageId) {
        let moved = self
            .run(
                "toast-edit-entry-failed",
                Action::MoveEntry { entry_id, page_id },
            )
            .await;

        let mut ui = self.ui;

        if moved {
            ui.select_entry_and_sync_page(self.app, Some(entry_id));
        }
    }

    pub async fn duplicate_entry(self, source: Entry, linked: bool) {
        let Some(page_id) = self
            .app
            .library()
            .read()
            .page_of(source.id())
            .map(|page| page.id)
        else {
            return;
        };

        let id = match EntryId::generate() {
            Ok(id) => id,
            Err(error) => return fail("toast-create-entry-failed", &error),
        };

        let source_id = source.id();

        let entry = Entry {
            id: id.to_string(),
            ..source
        };

        let mut actions = vec![Action::CreateEntry { entry, page_id }];

        if linked {
            actions.extend(
                self.app
                    .library()
                    .entries()
                    .read()
                    .values()
                    .filter(|entry| entry.id() != id)
                    .filter_map(|entry| {
                        link_duplicate(entry, source_id, id)
                            .map(|updated| field_updates(entry, &updated))
                    })
                    .flatten(),
            );
        }

        if !self
            .run("toast-create-entry-failed", Action::Batch(actions))
            .await
        {
            return;
        }

        let mut ui = self.ui;

        ui.select_entry_and_sync_page(self.app, Some(id));
    }
}

pub fn use_actions() -> Actions {
    Actions {
        client: use_client(),
        app: use_app(),
        ui: use_ui(),
    }
}
