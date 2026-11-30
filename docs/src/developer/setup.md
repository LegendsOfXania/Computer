# Getting Started

This page builds the extension of the round trip described in [Extensions](README.md): a *Player Join* event that starts a story when a player joins, and a *Send Message* action that sends a text to a player. The whole extension is a single file, shown in full first and explained piece by piece afterwards.

## Setting up the project

An extension is a Rust library that Pumpkin loads as a WebAssembly plugin. The project is a `cdylib` that depends on the Cosmos SDK and on the plugin API of Pumpkin v0.2.

```toml
[package]
name = "welcome"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
cosmos-sdk = { git = "https://github.com/LegendsOfXania/Computer" }
pumpkin-plugin-api = "..." # Use the lasted api version
```

The dependency has to be named `pumpkin-plugin-api`, as above. The SDK refers to it by that name in the code it generates.

You build it for the WebAssembly target of Pumpkin plugins:

```sh
cargo build --release --target wasm32-wasip3
```

The result, `target/wasm32-wasip3/release/welcome.wasm`, goes in the `plugins` folder of your server, next to Computer.

## The whole extension

```rust,ignore
use std::sync::OnceLock;

use cosmos_sdk::prelude::*;
use pumpkin_plugin_api::{
    Context, IpcMessage, Plugin, PluginId, PluginMetadata, Result, Server, TextComponent,
    events::PlayerJoinEvent, ipc, register_plugin, uuid,
};

static SERVER: OnceLock<Server> = OnceLock::new();

#[entry(kind = "player_join_event", icon = "login", color = "#45ba82")]
pub struct PlayerJoinEventEntry {
    #[base]
    base: EventEntry,
}

#[entry_listener]
async fn on_join(entry: PlayerJoinEventEntry, event: &mut PlayerJoinEvent) -> Result<()> {
    fire(event.player.get_id(), &entry).await?;
    Ok(())
}

#[entry(kind = "send_message_action", icon = "message", color = "#4aa3ff")]
#[tags(Triggerable)]
pub struct SendMessageActionEntry {
    #[base]
    base: ActionEntry,
    message: String,
    action_bar: bool,
}

impl Triggerable for SendMessageActionEntry {
    async fn execute(self, interaction: Interaction) -> Result<()> {
        let server = SERVER.get().ok_or("the server is not ready")?;
        let id = uuid::parse(&interaction.player).ok_or("invalid player id")?;
        let player = server.get_player_by_uuid(id).ok_or("the player is offline")?;

        player.send_system_message(TextComponent::text(&self.message), self.action_bar);
        Ok(())
    }
}

struct Welcome;

impl Plugin for Welcome {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "welcome".into(),
            version: "0.0.1".into(),
            authors: Vec::new(),
            description: "Welcome entries for Computer".into(),
            dependencies: vec!["computer".into()],
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let _ = SERVER.set(context.get_server());

        connect(|request| async move {
            ipc::send_ipc_message("computer".into(), request)
                .await
                .map_err(|_| "Computer is not reachable".to_string())?
        });

        listen(&context)?;
        load().await
    }

    async fn on_unload(&self, _context: Context) -> Result<()> {
        unload().await
    }

    async fn handle_ipc_message(
        &self,
        sender: PluginId,
        message: IpcMessage,
    ) -> Result<IpcMessage> {
        handle(sender, message).await
    }
}

register_plugin!(Welcome);
```

## Reading it

### The entries

`PlayerJoinEventEntry` is a kind of entry built on `EventEntry`, which means it is started by the game. It has no field of its own.
`SendMessageActionEntry` is built on `ActionEntry`, which means it does something, and it has two fields: the text, and a switch that sends it to the action bar instead of the chat. The line `#[tags(Triggerable)]` declares that Computer may ask for it to be run. [Create Entries](entries/README.md) defines all of this precisely.

### What `SendMessageActionEntry` does

`execute` is what runs when Computer triggers a `SendMessageActionEntry`. By then the SDK has already turned the data from the panel into the struct, so `self.message` is the text the designer typed. `interaction.player` is the UUID of the player the entry runs for, as text, and the function turns it back into a UUID to find that player with Pumpkin's API. Returning an error, as happens here if the player went offline, makes Computer report the message.

The function does not receive the server. That is why the plugin keeps it in `SERVER` when it loads, and reads it back here.

### What `on_join` does

`on_join` is attached to Pumpkin's player join event by `#[entry_listener]`. It receives a `PlayerJoinEventEntry` and the Pumpkin event. Its whole job is to fill the entry (there is nothing to fill for this one) and to fire it with the UUID of the player who joined. [EventEntry](entries/event.md) explains the rest.

### The plugin

`metadata` names the plugin and lists `computer` as a dependency, so that Pumpkin loads Computer first and refuses to load your extension if Computer is missing.

`on_load` does four things, and **the order matters**. It keeps the server for later. It calls `connect`, which gives the SDK its *transport*: a function that takes the bytes the SDK wants to send to Computer and returns the bytes Computer answers, here by using Pumpkin's messages between plugins. It calls `listen`, which registers with Pumpkin every function marked `#[entry_listener]`. Last, it calls `load`, which announces the extension to Computer. Computer answers by asking for the list of your kinds, and the SDK replies on its own, so everything it needs must already be in place. `load` returns an error if two of your kinds have the same name.

`handle_ipc_message` hands every message that Pumpkin delivers to your plugin to the SDK, which answers the requests of Computer and rejects messages from any other plugin. `on_unload` calls `unload`, which tells Computer that the entries of this extension are gone.

## Trying it

Start the server with Computer and your extension installed, and open the panel. *Player Join Event* and *Send Message Action* are now in the list of entries you can create. Create a Player Join Event, link a Send Message Action to it, write a text, and join the server: the message appears.