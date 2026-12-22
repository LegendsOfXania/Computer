use computer_model::{EntryDefinition, id::PageId, library::LibraryStoreExt};
use dioxus::prelude::*;

use crate::{
    components::action::use_actions,
    search::{Target, page_name},
    state::{
        app::{AppStoreExt, use_app},
        search::{SearchStoreExt, SearchStoreImplExt, use_search},
        ui::{UiStoreImplExt, use_ui},
    },
};

pub fn use_select(focused: Signal<bool>) -> Callback<Target> {
    let (app, mut ui, actions, mut search) = (use_app(), use_ui(), use_actions(), use_search());
    let mut active = use_context::<Signal<Option<usize>>>();
    let mut focused = focused;

    let mut close = move || {
        focused.set(false);
        active.set(None);
    };

    let create_entry = move |definition: EntryDefinition, page: PageId| async move {
        if let Some(entry) = actions.create_entry(&definition, page).await {
            ui.select_page_and_clear_entry(Some(page));
            ui.select_entry_and_sync_page(app, Some(entry));
        }
    };

    use_callback(move |target: Target| match target {
        Target::Entry(id) => {
            close();
            ui.select_entry_and_sync_page(app, Some(id));
        }

        Target::Page(id, _) => {
            let pending = search.pending().take();
            close();

            match pending {
                Some(definition) => _ = spawn(create_entry(definition, id)),
                None => ui.select_page_and_clear_entry(Some(id)),
            }
        }

        Target::NewPage(kind) => {
            let pending = search.pending().take();
            close();

            spawn(async move {
                let Some(id) = actions.create_page(page_name(kind), kind).await else {
                    return;
                };

                match pending {
                    Some(definition) => create_entry(definition, id).await,
                    None => ui.select_page_and_clear_entry(Some(id)),
                }
            });
        }

        Target::NewEntry(kind) => {
            let Some(definition) = app.registry().read().get(&kind).cloned() else {
                return;
            };

            let page = ui.selected_page().filter(|id| {
                app.library()
                    .pages()
                    .read()
                    .get(id)
                    .is_some_and(|page| page.kind.accepts(&definition))
            });

            match page {
                Some(page) => {
                    close();
                    spawn(create_entry(definition, page));
                }
                None => search.choose_page_for(definition),
            }
        }
    })
}