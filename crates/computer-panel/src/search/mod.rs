mod index;
mod query;

use std::cmp::Reverse;

use computer_model::{
    EntryDefinition,
    id::{EntryId, PageId},
    page::PageKind,
};
use frizbee::{Config, Matcher};

pub use index::{extension, index, page_name};
use query::Query;
pub use query::highlight;

const LIMIT: usize = 50;

#[derive(Clone, Copy, PartialEq)]
pub enum Category {
    Entry,
    NewEntry,
    Page,
    NewPage,
}

impl Category {
    pub const ALL: [Self; 4] = [Self::Entry, Self::NewEntry, Self::Page, Self::NewPage];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Category::NewEntry => "New entries",
            Category::Entry => "Existing entries",
            Category::NewPage => "New pages",
            Category::Page => "Existing pages",
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum Target {
    Entry(EntryId),
    NewEntry(String),
    Page(PageId, PageKind),
    NewPage(PageKind),
}

impl Target {
    const fn category(&self) -> Category {
        match self {
            Self::Entry(_) => Category::Entry,
            Self::NewEntry(_) => Category::NewEntry,
            Self::Page(..) => Category::Page,
            Self::NewPage(_) => Category::NewPage,
        }
    }

    fn id(&self) -> String {
        match self {
            Self::Entry(id) => id.to_string(),
            Self::Page(id, _) => id.to_string(),
            Self::NewEntry(_) | Self::NewPage(_) => String::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Item {
    pub target: Target,
    pub label: String,
    pub kind: String,
    pub page: String,
    pub chapter: String,
    keywords: String,
}

pub fn search(
    items: &[Item],
    input: &str,
    accepts: Option<&EntryDefinition>,
) -> Vec<(Category, Vec<Item>)> {
    let query = Query::parse(input);
    let mut scope = query.scope.clone();

    if accepts.is_some() {
        scope.retain(|category| matches!(category, Category::NewPage | Category::Page));

        if scope.is_empty() {
            scope = vec![Category::NewPage, Category::Page];
        }
    }

    let candidates: Vec<_> = items
        .iter()
        .filter(|item| scope.is_empty() || scope.contains(&item.target.category()))
        .filter(|item| query.allows(item))
        .filter(|item| match (accepts, &item.target) {
            (Some(definition), Target::NewPage(kind) | Target::Page(_, kind)) => {
                kind.accepts(definition)
            }
            _ => true,
        })
        .collect();

    let ranked = rank(candidates, &query);

    Category::ALL
        .into_iter()
        .filter_map(|category| {
            let items: Vec<_> = ranked
                .iter()
                .filter(|item| item.target.category() == category)
                .take(LIMIT)
                .map(|&item| item.clone())
                .collect();

            (!items.is_empty()).then_some((category, items))
        })
        .collect()
}

fn rank<'a>(candidates: Vec<&'a Item>, query: &Query) -> Vec<&'a Item> {
    if query.text().is_empty() {
        return candidates;
    }

    let patterns = query.patterns();

    if patterns.is_empty() {
        return Vec::new();
    }

    let mut matcher = Matcher::from_patterns(&patterns, &Config::default());
    let text = query.text().to_lowercase().replace("\\ ", " ");

    let haystacks: Vec<String> = candidates
        .iter()
        .map(|item| {
            if query.id {
                item.target.id()
            } else {
                item.keywords.clone()
            }
        })
        .collect();
    let labels: Vec<&str> = candidates.iter().map(|item| item.label.as_str()).collect();
    let by_label: Vec<_> = if query.id {
        Vec::new()
    } else {
        matcher.match_list(&labels)
    };

    let mut ranked: Vec<_> = matcher
        .match_list(&haystacks)
        .into_iter()
        .filter_map(|hit| {
            let item = *candidates.get(hit.index as usize)?;
            let key = match by_label.iter().find(|label| label.index == hit.index) {
                Some(label) => {
                    let name = item.label.to_lowercase();
                    let tier = match () {
                        () if name == text => 0,
                        () if name.starts_with(&text) => 1,
                        () => 2,
                    };

                    (tier, Reverse(label.score), hit.index)
                }
                None => (3, Reverse(hit.score), hit.index),
            };

            Some((key, item))
        })
        .collect();

    ranked.sort_unstable_by_key(|(key, _)| *key);
    ranked.into_iter().map(|(_, item)| item).collect()
}
