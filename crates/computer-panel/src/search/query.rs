use frizbee::Pattern;

use super::{Category, Item};

#[derive(Default)]
pub(super) struct Query {
    pub scope: Vec<Category>,
    pub kinds: Vec<String>,
    pub extensions: Vec<String>,
    pub chapters: Vec<String>,
    pub id: bool,
    text: String,
}

impl Query {
    pub fn parse(input: &str) -> Self {
        let mut query = Self::default();
        let mut words = Vec::new();

        for (_, token) in split(input) {
            if !query.apply(token) {
                words.push(token.replace('"', "").replace(' ', "\\ "));
            }
        }

        query.text = words.join(" ");
        query
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn patterns(&self) -> Vec<Pattern> {
        Pattern::parse_query(&self.text)
            .into_iter()
            .map(|pattern| {
                let typos = (pattern.needle.chars().count() / 4).min(2) as u16;
                pattern.max_typos(Some(typos))
            })
            .collect()
    }

    pub fn allows(&self, item: &Item) -> bool {
        any(&self.kinds, |kind| item.kind.eq_ignore_ascii_case(kind))
            && any(&self.extensions, |wanted| {
                super::extension(&item.kind).eq_ignore_ascii_case(wanted)
            })
            && any(&self.chapters, |chapter| {
                item.chapter
                    .split_at_checked(chapter.len())
                    .is_some_and(|(start, rest)| {
                        start.eq_ignore_ascii_case(chapter)
                            && (rest.is_empty() || rest.starts_with('.'))
                    })
            })
    }

    fn apply(&mut self, token: &str) -> bool {
        let Some(operator) = token.strip_prefix('!') else {
            return false;
        };
        let (name, value) = operator.split_once(':').unwrap_or((operator, ""));

        let list = match name.to_ascii_lowercase().as_str() {
            "e" | "entry" => self.within(&[Category::NewEntry, Category::Entry]),
            "ne" => self.within(&[Category::NewEntry]),
            "ee" => self.within(&[Category::Entry]),
            "p" | "page" => self.within(&[Category::NewPage, Category::Page]),
            "ep" => self.within(&[Category::Page]),
            "np" => self.within(&[Category::NewPage]),
            "k" | "kind" | "type" => &mut self.kinds,
            "ext" | "extension" => &mut self.extensions,
            "c" | "chapter" => &mut self.chapters,
            "id" if value.is_empty() => {
                self.id = true;
                return true;
            }
            _ => return false,
        };

        list.extend(
            value
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(|value| value.trim_matches([' ', '"']).to_owned())
                .filter(|value| !value.is_empty()),
        );

        true
    }

    fn within(&mut self, categories: &[Category]) -> &mut Vec<String> {
        self.scope.extend_from_slice(categories);
        &mut self.kinds
    }
}

pub fn highlight(input: &str) -> Vec<(&str, bool)> {
    let mut parts = Vec::new();
    let mut plain = 0;

    for (start, token) in split(input) {
        if Query::default().apply(token) {
            let end = start + token.len();

            parts.extend(input.get(plain..start).map(|text| (text, false)));
            parts.push((token, true));
            plain = end;
        }
    }

    parts.extend(input.get(plain..).map(|text| (text, false)));
    parts
}

fn any(filters: &[String], accepts: impl Fn(&str) -> bool) -> bool {
    filters.is_empty() || filters.iter().any(|filter| accepts(filter))
}

fn split(input: &str) -> Vec<(usize, &str)> {
    let (mut quoted, mut depth) = (false, 0_usize);

    input
        .split(|character: char| {
            match character {
                '"' => quoted = !quoted,
                '[' if !quoted => depth += 1,
                ']' if !quoted => depth = depth.saturating_sub(1),
                _ => {}
            }

            character.is_whitespace() && !quoted && depth == 0
        })
        .filter(|token| !token.is_empty())
        .map(|token| (token.as_ptr().addr() - input.as_ptr().addr(), token))
        .collect()
}

//todo: try to make the search engine working even when the word is not fully written ei: sequ -> sequence
//yeah, my English is as good as a sausage inside a car and waiting for its friend to join it. I know.