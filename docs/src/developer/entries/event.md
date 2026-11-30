# Event Entry

An `EventEntry` starts a story. Where an action is run by Computer, an event is started by the game:
a player joins, someone sends a chat message, a block is broken. Your extension watches the game and
tells Computer when something relevant happens, and Computer starts the stories that were waiting for it.

## Usage

Build the entry on `EventEntry`, and add a field for anything designers should be able to filter on.
An event with no field of its own, like a player joining, is as simple as this.

```rust,ignore
#[entry(kind = "player_join_event", icon = "login", color = "#45ba82")]
pub struct PlayerJoinEventEntry {
    #[base]
    base: EventEntry,
}
```

When the event happens, fill the entry with what occurred and fire it along with the UUID of the player concerned.
Computer compares it with the entries the designers created and runs the ones that match.

## Listening to the game

You still have to catch the Pumpkin event yourself before firing. 
The SDK offers `#[entry_listener]` so that this is the only code you write.

```rust,ignore
#[entry_listener]
async fn on_join(entry: PlayerJoinEventEntry, event: &mut PlayerJoinEvent) -> Result<(), String> {
    fire(event.player.uuid(), &entry).await?;
    Ok(())
}
```

The function receives an empty entry and the Pumpkin event. The SDK registers the handler for you,
and only calls it if at least one designer actually uses this kind of event, so an event nobody uses
costs nothing. When the listener needs to change or cancel the event, write `#[entry_listener(blocking)]`
and the changes you make to `event` are given back to Pumpkin.

> `#[entry_listener]` relies on the event API of Pumpkin's next plugin version, and cannot be used with the one currently published.

## Cancelable events

Some events can be canceled: the chat message is not sent, the block is not broken.
Build the entry on `CancelableEventEntry` for those. The designer then gets an option to cancel,
and `fire` returns `true` when the game event should be canceled, leaving you to do it with Pumpkin's API.

```rust,ignore
if fire(player_uuid, &entry).await? {
    // cancel the Pumpkin event here
}
```

For a plain `EventEntry` the returned value can be ignored.