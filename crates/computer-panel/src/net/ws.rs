use std::{convert::Infallible, pin::pin, time::Duration};

use computer_model::{
    id::Token,
    protocol::{
        PROTOCOL_VERSION,
        message::{ClientMessage, ProtocolMessage, ServerMessage},
    },
};
use dioxus::{logger::tracing::warn, prelude::*};
use dioxus_stores::Store;
use dioxus_timers::sleep;
use futures_util::{
    SinkExt, StreamExt,
    future::{Either, select},
    stream::{SplitSink, SplitStream},
};
use gloo_net::websocket::{Message, futures::WebSocket};

use crate::{
    net::{
        client::{Client, Requests},
        status::Status,
        timeout,
    },
    state::app::{App, AppStoreExt},
};

pub fn use_ws(app: Store<App>) -> Client {
    let requests = use_hook(|| CopyValue::new(Requests::default()));
    let tx = use_coroutine(move |rx| run(rx, app, requests));

    use_hook(move || Client::new(tx, app.into(), requests))
}

async fn run(
    mut rx: UnboundedReceiver<ClientMessage>,
    app: Store<App>,
    mut requests: CopyValue<Requests>,
) {
    loop {
        let Err(reason) = session(&mut rx, app, requests).await;

        let status = app.status().try_peek().map(|status| status.clone());

        if matches!(status, Ok(Status::Failed(_))) {
            return;
        }

        warn!("Connection lost: {reason}");

        let attempt = match status {
            Ok(Status::Reconnecting(attempt)) => attempt.saturating_add(1),
            _ => 1,
        };

        let _ = put(app.status(), Status::Reconnecting(attempt));

        if let Ok(mut requests) = requests.try_write() {
            requests.clear();
        }

        while rx.try_recv().is_ok() {}

        sleep(Duration::from_secs(u64::from(attempt).min(10))).await;
    }
}

async fn session(
    rx: &mut UnboundedReceiver<ClientMessage>,
    app: Store<App>,
    requests: CopyValue<Requests>,
) -> Result<Infallible, String> {
    let (url, token) = endpoint().await?;
    let token = token
        .filter(|token| !token.is_empty())
        .ok_or_else(|| failed(app, "net-no-token"))?;

    let (mut write, mut read) = WebSocket::open(&url)
        .map_err(|error| error.to_string())?
        .split();

    let hello = ClientMessage::Hello {
        version: PROTOCOL_VERSION,
        token: Token::from(token),
    };

    send(&mut write, &hello).await?;

    match timeout(receive(&mut read))
        .await
        .ok_or("Handshake timed out")??
    {
        ServerMessage::Handshake(Ok(player)) => {
            put(app.player(), player)?;
            put(app.status(), Status::Connected)?;
        }
        ServerMessage::Handshake(Err(reason)) => return Err(failed(app, reason)),
        _ => return Err("Unexpected message before the handshake".into()),
    }

    loop {
        match select(pin!(receive(&mut read)), rx.next()).await {
            Either::Left((message, _)) => handle(message?, app, requests)?,
            Either::Right((Some(message), _)) => send(&mut write, &message).await?,
            Either::Right((None, _)) => return Err("Request channel closed".into()),
        }
    }
}

fn failed(app: Store<App>, reason: impl Into<String>) -> String {
    let reason = reason.into();

    let _ = put(app.status(), Status::Failed(reason.clone()));

    reason
}

fn put<T: 'static>(mut target: impl Writable<Target = T>, value: T) -> Result<(), String> {
    *target.try_write().map_err(|error| error.to_string())? = value;

    Ok(())
}

fn handle(
    message: ServerMessage,
    app: Store<App>,
    mut requests: CopyValue<Requests>,
) -> Result<(), String> {
    match message {
        ServerMessage::Library(library) => put(app.library(), library),

        ServerMessage::Registry(definitions) => put(
            app.registry(),
            definitions
                .into_iter()
                .map(|definition| (definition.kind.clone(), definition))
                .collect(),
        ),

        ServerMessage::Players(players) => put(app.players(), players),

        ServerMessage::Response { id, result } => {
            requests
                .try_write()
                .map_err(|error| error.to_string())?
                .resolve(id, result);

            Ok(())
        }

        ServerMessage::Event { action, .. } => app
            .library()
            .try_write()
            .map_err(|error| error.to_string())?
            .apply(&action)
            .map(|_| ()),

        ServerMessage::Handshake(_) => Err("Unexpected handshake".into()),
    }
}

async fn receive(read: &mut SplitStream<WebSocket>) -> Result<ServerMessage, String> {
    match read
        .next()
        .await
        .ok_or("Connection closed")?
        .map_err(|error| error.to_string())?
    {
        Message::Bytes(bytes) => ServerMessage::decode(&bytes),
        Message::Text(_) => Err("Unexpected text message".into()),
    }
}

async fn send(
    write: &mut SplitSink<WebSocket, Message>,
    message: &ClientMessage,
) -> Result<(), String> {
    write
        .send(Message::Bytes(message.encode()?))
        .await
        .map_err(|error| error.to_string())
}

async fn endpoint() -> Result<(String, Option<String>), String> {
    document::eval(
        r#"return [
            (location.protocol === "https:" ? "wss://" : "ws://") + location.host,
            new URLSearchParams(location.hash.slice(1)).get("t"),
        ];"#,
    )
    .join()
    .await
    .map_err(|error| error.to_string())
}
