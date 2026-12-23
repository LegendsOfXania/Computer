use std::collections::HashMap;

use computer_model::id::EntryId;
use dioxus::{html::input_data::MouseButton, prelude::*};
use dioxus_flow::prelude::*;
use dioxus_primitives::context_menu::ContextMenuTrigger;

use super::{
    build::{Data, build},
    layout::layout,
    menu::Menu,
};
use crate::{
    components::icon::Icon,
    state::{
        app::{AppStoreExt, use_app},
        ui::{UiStoreImplExt, use_ui},
    },
};

const ORIGIN: Viewport = Viewport::new(60.0, 60.0, 1.0);

#[component]
pub fn Graph() -> Element {
    let (app, mut ui) = (use_app(), use_ui());

    let mut nodes = use_signal(Vec::<Node<Data>>::new);
    let mut edges = use_signal(Vec::<Edge>::new);
    let handle = use_flow_handle::<Data>();
    let mut target = use_signal(|| None);

    let graph = use_memo(move || match ui.selected_page() {
        Some(page) => build(&app.library().read(), &app.registry().read(), page),
        None => Default::default(),
    });

    let sizes = use_memo(move || {
        nodes
            .read()
            .iter()
            .map(|node| Some((node.id.clone(), node.measured?)))
            .collect::<Option<Vec<_>>>()
    });

    let width = use_memo(move || {
        handle
            .core()
            .map_or(0.0, |core| core.container.read().width)
    });

    use_effect(move || {
        let _ = ui.selected_page();
        handle.set_viewport(ORIGIN, 0);
    });

    use_effect(move || {
        let graph = graph.read();
        let selected = ui.selected_entry();

        let old: HashMap<_, _> = nodes
            .peek()
            .iter()
            .map(|node| (node.id.clone(), (node.position, node.measured)))
            .collect();

        let next: Vec<_> = graph
            .nodes
            .iter()
            .cloned()
            .map(|mut node| {
                if let Some(&(position, measured)) = old.get(&node.id) {
                    node.position = position;
                    node.measured = measured;
                }

                node.selected = selected.is_some_and(|id| id.as_str() == node.id);
                node
            })
            .collect();

        if selected.is_some() && !next.iter().any(|node| node.selected) {
            ui.select_entry_and_sync_page(app, None);
        }

        if *nodes.peek() != next {
            nodes.set(next);
        }

        if *edges.peek() != graph.edges {
            edges.set(graph.edges.clone());
        }
    });

    use_effect(move || {
        let Some(sizes) = sizes() else { return };

        let _ = edges.read();

        let positions = layout(sizes, &edges.peek(), graph.peek().is_static, width());

        let moved = nodes
            .peek()
            .iter()
            .any(|node| positions.get(&node.id).is_some_and(|p| *p != node.position));

        if moved {
            nodes.with_mut(|nodes| {
                for node in nodes {
                    if let Some(&position) = positions.get(&node.id) {
                        node.position = position;
                    }
                }
            });
        }
    });

    rsx! {
        Menu { target,
            Flow {
                nodes,
                edges,
                handle,
                fit_view: false,
                delete_key: false,
                nodes_draggable: false,
                min_zoom: 0.5,
                max_zoom: 1.5,

                on_node_click: move |id: String| {
                    ui.select_entry_and_sync_page(app, Some(id.as_str().into()));
                },

                on_pane_click: move |_| ui.select_entry_and_sync_page(app, None),

                node_view: move |ctx: NodeViewCtx<Data>| {
                    let id = EntryId::from(ctx.node.id.as_str());

                    rsx! {
                        ContextMenuTrigger {
                            div {
                                class: if ctx.node.data.foreign { "df-node-default foreign" } else { "df-node-default" },
                                onpointerdown: move |event| {
                                    if event.trigger_button() != Some(MouseButton::Primary) {
                                        event.stop_propagation();
                                    }
                                },
                                oncontextmenu: move |event| target.set(Some((id, event.client_coordinates()))),

                                Icon {
                                    name: ctx.node.data.icon.clone(),
                                    size: "1.75em",
                                    stroke_width: 2.0,
                                }
                                span { class: "df-node-label", "{ctx.node.label}" }
                            }
                        }
                    }
                },

                Background { variant: BackgroundVariant::Lines, gap: 72.0 }
            }
        }
    }
}
