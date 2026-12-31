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
    search::{Target, page_name},
    state::{
        app::{App, AppStoreExt, use_app},
        search::{Search, SearchStoreImplExt, use_search},
        ui::{Ui, UiStoreImplExt, use_ui},
    },
};

#[derive(Clone, Copy)]
pub struct Actions {
    client: Client,
    app: ReadStore<App>,
    ui: Store<Ui>,
    search: Store<Search>,
}

impl Actions {
    async fn run(self, title: &'static str, action: Action) -> bool {
        match self.client.request(action).await {
            Ok(()) => true,
            Err(error) => {
                warn!("{title}: {error}");
                false
            }
        }
    }

    pub async fn push(self) {
        match self.client.request(Action::Push).await {
            Ok(()) => {
                // TODO: toast.success(tid!("toast-push-succes"))
            }
            Err(error) => warn!("toast-push-failed: {error}"),
        }
    }

    pub async fn create_page(self, name: String, kind: PageKind) -> Option<PageId> {
        let page = match Page::new(name, kind) {
            Ok(page) => page,
            Err(error) => {
                warn!("toast-create-page-failed: {error}");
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
            .run(
                "toast-delete-page-failed",
                Action::DeletePage { page_id: id },
            )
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
                warn!("toast-create-entry-failed: {error}");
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

    pub async fn edit_field(self, entry_id: EntryId, field: String, values: Vec<Value>) {
        self.run(
            "toast-edit-entry-failed",
            Action::UpdateEntry {
                entry_id,
                field,
                values,
            },
        )
        .await;
    }

    pub async fn delete_entry(self, id: EntryId) {
        let deleted = self
            .run(
                "toast-delete-entry-failed",
                Action::DeleteEntry { entry_id: id },
            )
            .await;

        let mut ui = self.ui;

        if deleted && ui.selected_entry() == Some(id) {
            ui.select_entry_and_sync_page(self.app, None);
        }
    }

    pub async fn move_entry_to_page(self, entry_id: EntryId, page_id: PageId) {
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

    pub fn move_entry(mut self, entry_id: EntryId) {
        let Some(page) = self
            .app
            .library()
            .read()
            .page_of(entry_id)
            .cloned()
        else {
            return;
        };

        self.search.open(
            format!("!ep !np !kind:{}", page.kind.as_str()),
            move |target| match target {
                Target::Page(page_id, _) => {
                    spawn(self.move_entry_to_page(entry_id, page_id));
                }

                Target::NewPage(kind) => {
                    spawn(async move {
                        if let Some(page_id) = self.create_page(page_name(kind), kind).await {
                            self.move_entry_to_page(entry_id, page_id).await;
                        }
                    });
                }

                _ => {}
            },
        );
    }

    pub async fn duplicate_entry(self, mut source: Entry, linked: bool) {
        let source_id = source.id();

        let Some(page_id) = self
            .app
            .library()
            .read()
            .page_of(source_id)
            .map(|page| page.id)
        else {
            return;
        };

        let id = match EntryId::generate() {
            Ok(id) => id,
            Err(error) => {
                warn!("toast-create-entry-failed: {error}");
                return;
            }
        };

        let mut copy = Entry {
            id: id.to_string(),
            ..source.clone()
        };
        let mut link = None;

        if let Some(at) = source.get("triggers").map(|triggers| triggers.index()) {
            copy.set("triggers", [Value::List(0)]);

            if linked && source.insert(at, [Value::from(id)]) {
                link = source.get("triggers").map(|triggers| Action::UpdateEntry {
                    entry_id: source_id,
                    field: "triggers".into(),
                    values: triggers.subtree().to_vec(),
                });
            }
        }

        let mut actions = vec![Action::CreateEntry {
            entry: copy,
            page_id,
        }];
        actions.extend(link);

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
        search: use_search(),
    }
}
