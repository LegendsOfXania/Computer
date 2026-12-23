use std::collections::BTreeMap;

use computer_model::{id::PageId, page::Page};
use dioxus::prelude::*;
use dioxus_primitives::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

use crate::{
    components::{header::empty::Empty, icon::Icon},
    state::ui::{UiStoreImplExt, use_ui},
};

#[css_module("assets/style/header/library/tree.css")]
struct Styles;

#[derive(Clone, PartialEq)]
pub struct Leaf {
    id: PageId,
    name: String,
    icon: &'static str,
}

#[derive(Clone, PartialEq)]
pub struct Node {
    pages: Vec<Leaf>,
    chapters: Vec<(String, Node)>,
}

struct Builder {
    min: i32,
    pages: Vec<(i32, Leaf)>,
    children: BTreeMap<String, Builder>,
}

impl Builder {
    const fn new() -> Self {
        Self {
            min: i32::MAX,
            pages: Vec::new(),
            children: BTreeMap::new(),
        }
    }

    fn build(mut self) -> Node {
        self.pages.sort_by_key(|(priority, _)| *priority);

        let mut children: Vec<_> = self.children.into_iter().collect();
        children.sort_by_key(|(_, child)| child.min);

        Node {
            pages: self.pages.into_iter().map(|(_, leaf)| leaf).collect(),
            chapters: children
                .into_iter()
                .map(|(name, child)| (name, child.build()))
                .collect(),
        }
    }
}

pub fn build<'a>(pages: impl Iterator<Item = &'a Page>) -> Node {
    let mut root = Builder::new();

    for page in pages {
        let mut node = &mut root;

        for segment in page
            .chapter
            .iter()
            .flat_map(|chapter| chapter.split('.'))
            .map(str::trim)
            .filter(|segment| !segment.is_empty())
        {
            node = node
                .children
                .entry(segment.to_owned())
                .or_insert_with(Builder::new);
            node.min = node.min.min(page.priority);
        }

        node.pages.push((
            page.priority,
            Leaf {
                id: page.id,
                name: page.name.clone(),
                icon: page.kind.icon(),
            },
        ));
    }

    root.build()
}

#[component]
pub fn Tree(node: Node) -> Element {
    rsx! {
        div { class: Styles::tree,
            if node.pages.is_empty() && node.chapters.is_empty() {
                Empty { icon: "inbox", label: "No pages yet" }
            } else {
                Branch { node }
            }
        }
    }
}

#[component]
fn Branch(node: Node) -> Element {
    rsx! {
        for leaf in node.pages {
            Row { key: "p{leaf.id}", leaf }
        }
        for (name , node) in node.chapters {
            Chapter { key: "c{name}", name, node }
        }
    }
}

#[component]
fn Row(leaf: Leaf) -> Element {
    let mut ui = use_ui();
    let id = leaf.id;
    let selected = ui.selected_page() == Some(id);

    rsx! {
        button {
            class: Styles::row,
            "data-selected": selected,
            onclick: move |_| {
                if !selected {
                    ui.select_page_and_clear_entry(Some(id));
                }
            },

            Icon { name: leaf.icon }
            span { class: Styles::grow, "{leaf.name}" }
        }
    }
}

#[component]
fn Chapter(name: String, node: Node) -> Element {
    rsx! {
        Collapsible { default_open: true,
            CollapsibleTrigger { class: Styles::row,
                span { class: Styles::chevron, Icon { name: "chevron-right" } }
                Icon { name: "folder" }
                span { class: Styles::grow, "{name}" }
            }
            CollapsibleContent { class: Styles::nested, Branch { node } }
        }
    }
}
