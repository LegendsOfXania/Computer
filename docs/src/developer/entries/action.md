# Action Entry

The `Action Entry` defines an action to take. When it is triggered, it will run its execute method.
After which it will trigger all the next entries in the chain.

## Usage

Build the entry on `ActionEntry` and declare it `Triggerable`, then describe what it does.

```rust,ignore
#[entry(kind = "send_message_action", icon = "message", color = "#4aa3ff")]
#[tags(Triggerable)]
pub struct SendMessageActionEntry {
    #[base]
    base: ActionEntry,
    message: String,
}

impl Triggerable for PlayerJoinEventEntry {
    async fn execute(self, interaction: Interaction) -> Result<(), String> {
        // Get the player inside of the Interaction and do something with it
        Ok(())
    }
}
```

An entry built on `ActionEntry` that is not `Triggerable` can still be placed in the panel,
but Computer will never ask your extension to run it. Declaring `Triggerable` without
writing the `impl` does not compile, so the opposite mistake cannot happen.

The `Interaction` tells you who the entry is running for. Its `player` field is the UUID of the player
the story is playing out for, which you use to find them with Pumpkin's API. (`server.get-player-by-id()`)

## Actions that take time

Computer considers an action to be running until `execute` returns.
For something that lasts, such as a countdown or waiting for the player to do something,
wait inside the function. Nothing else is needed, the next entries start when you return.

## When something goes wrong

If the action cannot be done, return an error with a clear message. Computer reports it,
which makes it the first place designers and server owners will look when a story does not behave.

## Being stopped

Computer may stop an action that is still running.It does so by dropping your function at its next `.await`
and then receives an error saying that the task was canceled. In practice this means that any `.await`
can be the last thing your action does. If you hold something that must be released,
like a temporary boss bar, put it in a value that cleans up after itself when dropped,
rather than counting on code written at the end of the function.