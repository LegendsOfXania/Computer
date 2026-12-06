use std::collections::HashMap;

use computer_model::{EntryDefinition, Library};
use dioxus::prelude::Store;

use crate::state::Status;

#[derive(Default, Store)]
pub struct App {
    pub library: Library,
    pub registry: HashMap<String, EntryDefinition>,
    pub status: Status,
    pub player: Option<String>,
    pub players: Vec<String>,
}
