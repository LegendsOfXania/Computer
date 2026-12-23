use std::collections::HashMap;

use computer_model::{EntryDefinition, Library, page::PageKind};

use super::{Item, Target};

pub fn index(library: &Library, registry: &HashMap<String, EntryDefinition>) -> Vec<Item> {
    let mut definitions: Vec<_> = registry.values().collect();
    definitions.sort_by_key(|definition| &definition.kind);

    let mut pages: Vec<_> = library.pages.values().collect();
    pages.sort_by_key(|page| (page.priority, &page.name));

    let new_entries = definitions.into_iter().map(|definition| Item {
        target: Target::NewEntry(definition.kind.clone()),
        label: definition.kind.clone(),
        kind: definition.kind.clone(),
        page: String::new(),
        chapter: String::new(),
        keywords: format!("{} new {}", definition.kind, definition.tags.join(" ")),
    });

    let entries = pages.iter().flat_map(|page| {
        let chapter = page.chapter.clone().unwrap_or_default();

        page.entries
            .iter()
            .filter_map(|id| library.entries.get(id))
            .map(move |entry| Item {
                target: Target::Entry(entry.id()),
                label: entry.label().into(),
                kind: entry.kind.clone(),
                page: page.name.clone(),
                keywords: format!(
                    "{} {} {} {chapter} {}",
                    entry.label(),
                    entry.kind,
                    entry.id(),
                    page.name
                ),
                chapter: chapter.clone(),
            })
    });

    let new_pages = PageKind::ALL.into_iter().map(|kind| Item {
        target: Target::NewPage(kind),
        label: page_name(kind),
        kind: kind.as_str().into(),
        page: String::new(),
        chapter: String::new(),
        keywords: format!("{} {}", page_name(kind), kind.as_str()),
    });

    let existing_pages = pages.iter().map(|page| {
        let kind = page.kind.as_str();
        let chapter = page.chapter.clone().unwrap_or_default();

        Item {
            target: Target::Page(page.id, page.kind),
            label: page.name.clone(),
            kind: kind.into(),
            page: String::new(),
            keywords: format!("{} {kind} {} {chapter}", page.name, page.id),
            chapter,
        }
    });

    new_entries
        .chain(entries)
        .chain(new_pages)
        .chain(existing_pages)
        .collect()
}

pub fn page_name(kind: PageKind) -> String {
    let mut letters = kind.as_str().chars();
    let kind: String = letters
        .next()
        .map(|first| first.to_ascii_uppercase())
        .into_iter()
        .chain(letters)
        .collect();

    format!("New {kind} Page")
}

pub fn extension(kind: &str) -> &str {
    kind.split_once(':').map_or("", |(extension, _)| extension)
}
