use std::collections::HashMap;

use computer_model::{
    Entry, EntryDefinition, Field, FieldKind, Library, Value,
    id::{EntryId, PageId},
    page::{Page, PageKind},
    protocol::message::ClientMessage,
};
use dioxus::prelude::*;
use dioxus_stores::Store;
use futures_util::StreamExt;

use crate::{
    net::{
        client::{Client, Requests},
        status::Status,
    },
    state::app::{App, AppStoreExt},
};

pub fn use_mock(app: Store<App>) -> Client {
    let requests = use_hook(|| CopyValue::new(Requests::default()));
    let tx = use_coroutine(move |rx| run(rx, app, requests));

    use_hook(move || Client::new(tx, app.into(), requests))
}

async fn run(
    mut rx: UnboundedReceiver<ClientMessage>,
    app: Store<App>,
    mut requests: CopyValue<Requests>,
) {
    app.library().set(library());
    app.registry().set(registry());
    app.player().set(Some("mock".into()));
    app.status().set(Status::Connected);

    while let Some(message) = rx.next().await {
        if let ClientMessage::Request { id, action } = message {
            let result = app.library().write().apply(&action).map(|_| ());

            if let Ok(mut requests) = requests.try_write() {
                requests.resolve(id, result);
            }
        }
    }
}

fn definition(kind: &str, tags: &[&str], icon: &str, color: &str) -> EntryDefinition {
    EntryDefinition {
        kind: kind.into(),
        tags: tags.iter().map(|tag| (*tag).into()).collect(),
        fields: vec![
            Field::new("name", FieldKind::String),
            Field::new("message", FieldKind::String),
            Field::new("delay", FieldKind::Int),
            Field::new("silent", FieldKind::Bool),
            Field::new("triggers", FieldKind::List),
            Field::new("", FieldKind::Reference),
        ],
        icon: icon.into(),
        color: color.into(),
        version: 0,
    }
}

fn flagged(name: &str, kind: FieldKind, flag: &str) -> Field {
    let mut field = Field::new(name, kind);
    field.flags.insert(flag.into(), "true".into());
    field
}

/// One field of each composite kind, to try the inspector.
fn showcase() -> Vec<Field> {
    let text = |name| Field::new(name, FieldKind::String);

    vec![
        flagged("description", FieldKind::String, "multiline"),
        Field::new(
            "sound",
            FieldKind::Enum(vec!["ding".into(), "bell".into(), "pop".into()]),
        ),
        flagged("volume", FieldKind::Float, "optional"),
        Field::new("title", FieldKind::Struct(2)),
        text("text"),
        Field::new("fade", FieldKind::Int),
        Field::new("placeholders", FieldKind::Map),
        text(""),
        text(""),
        Field::new(
            "location",
            FieldKind::Variant(vec![("player".into(), 0), ("world".into(), 2)]),
        ),
        text("world"),
        Field::new("height", FieldKind::Int),
    ]
}

fn registry() -> HashMap<String, EntryDefinition> {
    let mut registry: HashMap<String, EntryDefinition> = [
        definition("trigger", &["sequence"], "zap", "#ff5229"),
        definition("message", &["sequence"], "message", "#6aa9ff"),
        definition("give", &["sequence"], "gift", "#45ba82"),
        definition("action", &["sequence"], "flag", "#ffaf01"),
        definition("delay", &["sequence"], "hourglass", "#b78cff"),
        definition("note", &["sequence"], "note", ""),
        definition("npc", &["static"], "user", "#f05b62"),
    ]
    .into_iter()
    .map(|definition| (definition.kind.clone(), definition))
    .collect();

    if let Some(message) = registry.get_mut("message") {
        message.fields.extend(showcase());
    }

    registry
}

fn entry(id: &str, kind: &str, name: &str, links: &[&str]) -> Entry {
    let mut entry = Entry::new(id.into(), kind.into(), 0);

    entry.set("name", [Value::from(name)]);
    entry.set("message", [Value::from("Hello {player}")]);
    entry.set("delay", [Value::Int(20)]);
    entry.set("silent", [Value::Bool(false)]);

    let mut triggers = vec![Value::List(u32::try_from(links.len()).unwrap_or_default())];
    triggers.extend(links.iter().map(|id| Value::from(EntryId::from(*id))));
    entry.set("triggers", triggers);

    entry
}

fn page(
    library: &mut Library,
    id: &str,
    name: &str,
    kind: PageKind,
    chapter: Option<&str>,
    entries: Vec<Entry>,
) {
    let id = PageId::from(id);

    library.pages.insert(
        id,
        Page {
            id,
            kind,
            name: name.into(),
            priority: i32::try_from(library.pages.len()).unwrap_or_default(),
            chapter: chapter.map(Into::into),
            entries: entries.iter().map(Entry::id).collect(),
        },
    );

    library
        .entries
        .extend(entries.into_iter().map(|entry| (entry.id(), entry)));
}

fn library() -> Library {
    let mut library = Library::default();

    page(
        &mut library,
        "intro",
        "Intro",
        PageKind::Sequence,
        None,
        vec![
            entry("i01", "trigger", "Player joins", &["i02"]),
            entry("i02", "message", "Greet the player", &["i03", "i04"]),
            entry("i03", "give", "Give the starter sword", &["i05", "n01"]),
            entry("i04", "action", "Kick the player", &["i05"]),
            entry("i05", "delay", "Wait", &["i06"]),
            entry("i06", "action", "Open the first quest", &["q01"]),
            entry("i07", "note", "Unlinked note", &["n01"]),
            entry("i08", "unknown", "Kind missing from the registry", &[]),
        ],
    );

    page(
        &mut library,
        "quests",
        "First quests",
        PageKind::Sequence,
        Some("story"),
        vec![
            entry("q01", "trigger", "Talk to the blacksmith", &["q02", "q03"]),
            entry("q02", "message", "Ask about the missing hammer", &["q04"]),
            entry("q03", "message", "Threaten him", &["q04", "q05"]),
            entry("q04", "give", "Receive a map", &["q06"]),
            entry("q05", "action", "Start a fight", &["q06"]),
            entry("q06", "delay", "Travel", &["q07", "q08"]),
            entry("q07", "message", "Find the hammer in the cave", &["q09"]),
            entry("q08", "message", "Find nothing", &["q09"]),
            entry("q09", "action", "Go back to the village", &["q10"]),
            entry(
                "q10",
                "message",
                "A very long label to see how a node behaves when its name is really too long",
                &["q11", "q12"],
            ),
            entry("q11", "give", "Reward", &[]),
            entry("q12", "action", "Restart from the greeting", &["i02"]),
        ],
    );

    page(
        &mut library,
        "npcs",
        "Villagers",
        PageKind::Static,
        Some("world"),
        [
            "Aldric", "Brenna", "Cedric", "Dara", "Elowen", "Fenn", "Gwyn", "Hale", "Isolde",
            "Joren", "Kira", "Lorcan", "Mira", "Nolan", "Orla", "Pike", "Quinn", "Rowan",
        ]
        .iter()
        .enumerate()
        .map(|(index, name)| entry(&format!("n{:02}", index + 1), "npc", name, &[]))
        .collect(),
    );

    let kinds = ["trigger", "message", "give", "action", "delay"];
    let total = 300;

    page(
        &mut library,
        "stress",
        "Stress",
        PageKind::Sequence,
        Some("story.debug"),
        (0..total)
            .map(|index| {
                let links: Vec<String> = [2 * index + 1, 2 * index + 2]
                    .into_iter()
                    .filter(|target| *target < total)
                    .map(|target| format!("s{target:03}"))
                    .collect();
                let links: Vec<&str> = links.iter().map(String::as_str).collect();
                let kind = kinds.get(index % kinds.len()).copied().unwrap_or("message");

                entry(
                    &format!("s{index:03}"),
                    kind,
                    &format!("Entry {index}"),
                    &links,
                )
            })
            .collect(),
    );

    library
}
