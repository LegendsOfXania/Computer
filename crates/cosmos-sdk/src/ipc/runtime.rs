use computer_model::{EntryDefinition, Trigger, ipc::extension};

use super::registry;

const COMPUTER: &str = env!("CARGO_PKG_NAME");

pub(super) struct Runtime;

impl extension::Handler for Runtime {
    async fn register(&self) -> Result<Vec<EntryDefinition>, String> {
        Ok(registry::definitions())
    }

    async fn unregister(&self) -> Result<(), String> {
        registry::reset();

        Ok(())
    }

    async fn active_kinds(&self, kinds: Vec<String>) -> Result<(), String> {
        registry::set_active(kinds);

        Ok(())
    }

    async fn trigger_entry(&self, trigger: Trigger) -> Result<(), String> {
        let Trigger {
            entry,
            interaction,
            task,
        } = trigger;

        registry::run_task(task, entry, interaction).await
    }

    async fn cancel(&self, task: String) -> Result<(), String> {
        registry::cancel_task(&task)
    }
}

pub async fn handle(sender: impl AsRef<str>, message: impl AsRef<[u8]>) -> Result<Vec<u8>, String> {
    let sender = sender.as_ref();

    if sender != COMPUTER {
        return Err(format!("`{sender}` is not Computer."));
    }

    extension::serve(&Runtime, message.as_ref()).await
}
