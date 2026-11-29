use std::{fmt::Display, pin::Pin, sync::Arc};

use arc_swap::ArcSwapOption;
use computer_model::{
    Fire,
    ipc::{Transport, engine},
};

use super::registry;
use crate::RegisteredEntry;

type Link =
Box<dyn Fn(Vec<u8>) -> Pin<Box<dyn Future<Output = Result<Vec<u8>, String>>>> + Send + Sync>;

static LINK: ArcSwapOption<Link> = ArcSwapOption::const_empty();

pub fn connect<F, R>(send: F)
where
    F: Fn(Vec<u8>) -> R + Send + Sync + 'static,
    R: Future<Output = Result<Vec<u8>, String>> + 'static,
{
    LINK.store(Some(Arc::new(Box::new(move |request| {
        Box::pin(send(request))
    }))));
}

struct Computer;

impl Transport for Computer {
    async fn send(&self, request: Vec<u8>) -> Result<Vec<u8>, String> {
        let link = LINK
            .load_full()
            .ok_or_else(|| "not connected to Computer, call `connect` first".to_owned())?;

        link(request).await
    }
}

pub async fn load() -> Result<(), String> {
    registry::validate()?;

    engine::load(&Computer).await
}

pub async fn unload() -> Result<(), String> {
    registry::reset();

    engine::unload(&Computer).await
}

pub async fn fire<E: RegisteredEntry>(player: impl Display, entry: &E) -> Result<bool, String> {
    engine::fire_event(
        &Computer,
        &Fire {
            player: player.to_string(),
            kind: E::KIND.to_owned(),
            values: entry.values(),
        },
    )
        .await
}