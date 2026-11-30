# Extensions

Computer does not come with anything a designer can use.

It keeps the library, the pages and the links between entries, it serves the panel, and it decides what runs and when.

But the entries themselves, the things you drop on a page to send a message, give an item or react to a player joining, all come from extensions.

An extension is a Pumpkin plugin written with the Cosmos SDK. It lives next to Computer, not inside it, and it has a narrow job.

It describes its entries so the panel can show them and let designers fill them in. It runs an action when Computer asks for it. And it tells Computer when something happened in the game, so that a story can start.

It never reads a page, never looks at the library and never decides what comes next, which is why an extension stays small: you write what an entry is and what it does, and Computer does the rest.

Extensions are written in Rust. Support for other languages is possible, and the SDK is designed with that in mind, but only Rust is available today.

The SDK is young and will change. Only the first building blocks exist, actions and events, and parts of the API depend on Pumpkin's next plugin version.