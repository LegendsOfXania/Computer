use std::collections::HashMap;

use computer_model::{EntryDefinition, Library};
use dioxus::prelude::*;
use dioxus_stores::ReadStore;

use crate::net::status::Status;

#[derive(Default, Store)]
pub struct App {
    pub library: Library,
    pub registry: HashMap<String, EntryDefinition>,
    pub status: Status,
    pub player: Option<String>,
    pub players: Vec<String>,
}
pub fn use_app() -> ReadStore<App> {
    use_context()
}
