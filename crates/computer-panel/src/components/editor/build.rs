use std::collections::{HashMap, HashSet};

use computer_model::{EntryDefinition, Library, id::PageId, page::PageKind};
use dioxus_flow::prelude::*;
use indexmap::IndexSet;

#[derive(Clone, PartialEq)]
pub struct Data {
    pub icon: String,
    pub foreign: bool,
}

#[derive(Default, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node<Data>>,
    pub edges: Vec<Edge>,
    pub is_static: bool,
}

pub fn build(
    library: &Library,
    registry: &HashMap<String, EntryDefinition>,
    page: PageId,
) -> Graph {
    let Some(page) = library.pages.get(&page) else {
        return Graph::default();
    };

    let is_static = page.kind == PageKind::Static;

    let statics: HashSet<_> = library
        .pages
        .values()
        .filter(|page| page.kind == PageKind::Static)
        .flat_map(|page| &page.entries)
        .collect();

    let local: IndexSet<_> = page
        .entries
        .iter()
        .filter(|id| library.entries.contains_key(*id))
        .collect();

    let mut links = Vec::new();
    let mut foreign = IndexSet::new();

    if !is_static {
        for &source in &local {
            let Some(entry) = library.entries.get(source) else {
                continue;
            };

            for target in entry.references() {
                if target == *source
                    || statics.contains(&target)
                    || !library.entries.contains_key(&target)
                {
                    continue;
                }

                if !local.contains(&target) {
                    foreign.insert(target);
                }

                links.push((*source, target));
            }
        }
    }

    let look = |kind: &str| {
        registry.get(kind).map_or(("circle", ""), |definition| {
            (definition.icon.as_str(), definition.color.as_str())
        })
    };

    let nodes = local
        .iter()
        .map(|id| (**id, false))
        .chain(foreign.iter().map(|id| (*id, true)))
        .filter_map(|(id, foreign)| {
            let entry = library.entries.get(&id)?;
            let (icon, color) = look(&entry.kind);

            Some(
                Node::with_data(
                    id.as_str(),
                    entry.label(),
                    Point::ZERO,
                    Data {
                        icon: icon.to_owned(),
                        foreign,
                    },
                )
                    .style(format!("--node-color: {color};"))
                    .sides(Side::Left, Side::Right)
                    .selectable(!foreign)
                    .draggable(false),
            )
        })
        .collect();

    let edges = links
        .into_iter()
        .map(|(source, target)| {
            let color = library
                .entries
                .get(&source)
                .map_or("", |entry| look(&entry.kind).1);

            let mut edge = Edge::new(source.as_str(), target.as_str()).kind(EdgeKind::SmoothStep);

            if foreign.contains(&target) {
                edge = edge.class("cross-page");
            }

            if !color.is_empty() {
                edge = edge.style(format!("stroke: {color};"));
            }

            edge.selectable = false;
            edge
        })
        .collect();

    Graph {
        nodes,
        edges,
        is_static,
    }
}