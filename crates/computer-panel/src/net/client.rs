use std::collections::HashMap;

use computer_model::protocol::{action::Action, message::ClientMessage};
use dioxus::prelude::*;
use dioxus_stores::ReadStore;
use futures_channel::oneshot::{self, Sender};

use crate::{
    net::{status::Status, timeout},
    state::app::{App, AppStoreExt},
};

type Answer = Result<(), String>;

#[derive(Default)]
pub struct Requests {
    next: u64,
    senders: HashMap<u64, Sender<Answer>>,
}

impl Requests {
    pub fn resolve(&mut self, id: u64, answer: Answer) {
        if let Some(sender) = self.senders.remove(&id) {
            let _ = sender.send(answer);
        }
    }

    pub fn clear(&mut self) {
        self.senders.clear();
    }
}

#[derive(Clone, Copy)]
pub struct Client {
    tx: Coroutine<ClientMessage>,
    app: ReadStore<App>,
    requests: CopyValue<Requests>,
}

impl Client {
    pub fn new(
        tx: Coroutine<ClientMessage>,
        app: ReadStore<App>,
        requests: CopyValue<Requests>,
    ) -> Self {
        Self { tx, app, requests }
    }

    pub async fn request(mut self, action: Action) -> Answer {
        if !matches!(
            self.app.status().try_peek().as_deref(),
            Ok(Status::Connected)
        ) {
            return Err("net-not-connected".into());
        }

        let (sender, receiver) = oneshot::channel();

        let id = {
            let mut requests = self.requests.try_write().map_err(|_| "net-closed")?;
            let id = requests.next;

            requests.next += 1;
            requests.senders.insert(id, sender);

            id
        };

        self.tx.send(ClientMessage::Request { id, action });

        if let Some(answer) = timeout(receiver).await {
            return answer.unwrap_or_else(|_| Err("net-closed".into()));
        }

        if let Ok(mut requests) = self.requests.try_write() {
            requests.senders.remove(&id);
        }

        Err("net-timeout".into())
    }
}

pub fn use_client() -> Client {
    use_context()
}
