mod registry;
mod runtime;
mod transport;

pub use computer_model::ipc::{Transport, engine};
pub use registry::{is_active, register, register_triggerable};
pub use transport::{connect, fire_event, load, unload};

use computer_model::ipc::extension;

use self::runtime::Runtime;

const COMPUTER: &str = env!("CARGO_PKG_NAME");

pub async fn handle(sender: impl AsRef<str>, message: impl AsRef<[u8]>) -> Result<Vec<u8>, String> {
    let sender = sender.as_ref();

    if sender != COMPUTER {
        return Err(format!("`{sender}` is not Computer."));
    }

    extension::serve(&Runtime, message.as_ref()).await
}