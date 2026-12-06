use std::collections::HashMap;
use dioxus::prelude::Store;
use computer_model::{EntryDefinition, Library};
use crate::state::Status;

#[derive(Default, Store)]
struct App {
    pub library: Library,
    pub registry: HashMap<String, EntryDefinition>,
    pub status: Status,
    pub player: Option<String>,
    pub players: Vec<String>
}