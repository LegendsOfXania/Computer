use computer_model::{id::EntryId, library::LibraryStoreExt};
use dioxus::{html::geometry::ClientPoint, prelude::*};
use dioxus_primitives::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem,
};

use crate::{
    components::{
        action::use_actions,
        icon::Icon,
    },
    search::{Target, page_name},
    state::{search::{SearchStoreImplExt, use_search}, app::{AppStoreExt, use_app}},
};

#[css_module("assets/style/editor/menu.css")]
struct Styles;

#[component]
pub fn Menu(target: ReadSignal<Option<(EntryId, ClientPoint)>>, children: Element) -> Element {
    let (app, actions, mut search) = (use_app(), use_actions(), use_search());
    let mut open = use_signal(|| false);

    let at = target().map_or_else(ClientPoint::default, |(_, at)| at);

    let duplicate = move |linked| {
        if let Some((id, _)) = target()
            && let Some(entry) = app.library().entries().read().get(&id).cloned()
        {
            spawn(actions.duplicate_entry(entry, linked));
        }
    };

    let move_to = move |_| {
        let Some((entry_id, _)) = target() else {
            return;
        };

        let Some(page) = app
            .library()
            .pages()
            .read()
            .values()
            .find(|page| page.entries.contains(&entry_id))
            .cloned()
        else {
            return;
        };

        search.open(format!("!ep !np !kind:{}", page.kind.as_str()), move |target| {
            match target {
                Target::Page(page_id, _) => {
                    spawn(actions.move_entry(entry_id, page_id));
                }

                Target::NewPage(kind) => {
                    spawn(async move {
                        if let Some(page_id) =
                            actions.create_page(page_name(kind), kind).await
                        {
                            actions.move_entry(entry_id, page_id).await;
                        }
                    });
                }

                _ => {}
            }
        });
    };

    rsx! {
        ContextMenu {
            class: Styles::root,
            open: Some(open()),
            on_open_change: move |value| open.set(value),
            style: "--x: {at.x}px; --y: {at.y}px",

            div {
                class: Styles::root,
                onpointerdown: move |_| open.set(false),
                {children}
            }

            ContextMenuContent {
                class: Styles::menu,

                ContextMenuItem {
                    class: Styles::item,
                    index: 0usize,
                    value: "Duplicate",
                    on_select: move |_| duplicate(false),

                    Icon { name: "copy" }
                    "Duplicate"
                }

                ContextMenuItem {
                    class: Styles::item,
                    index: 1usize,
                    value: "Duplicate & Link",
                    on_select: move |_| duplicate(true),

                    Icon { name: "link" }
                    "Duplicate & Link"
                }

                ContextMenuItem {
                    class: Styles::item,
                    index: 2usize,
                    value: "Delete",
                    on_select: move |_| {
                        if let Some((id, _)) = target() {
                            spawn(actions.delete_entry(id));
                        }
                    },

                    Icon { name: "trash" }
                    "Delete"
                }

                ContextMenuItem {
                    class: Styles::item,
                    index: 3usize,
                    value: "Move to",
                    on_select: move_to,

                    Icon { name: "switch" }
                    "Move to"
                }
            }
        }
    }
}
