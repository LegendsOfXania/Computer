use std::{
    mem,
    pin::Pin,
    sync::{Arc, LazyLock},
};

use arc_swap::ArcSwap;
use computer_model::{Entry as ModelEntry, EntryDefinition, Interaction, Trigger, ipc::extension};
pub use computer_model::ipc::{Transport, engine};
use futures_util::future::{AbortHandle, abortable};
use indexmap::{IndexMap, IndexSet};
use parking_lot::Mutex;

use crate::{RegisteredEntry, primitives::trigger::Triggerable};

const COMPUTER: &str = env!("CARGO_PKG_NAME");

type Execute = fn(ModelEntry, Interaction) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send>>;

type Registry = IndexMap<String, (EntryDefinition, Option<Execute>)>;

static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(Mutex::default);
static ACTIVE: LazyLock<ArcSwap<IndexSet<String>>> = LazyLock::new(ArcSwap::default);
static TASKS: LazyLock<Mutex<IndexMap<String, AbortHandle>>> = LazyLock::new(Mutex::default);

fn add<T: RegisteredEntry>(execute: Option<Execute>) {
    let definition = T::definition();

    REGISTRY.lock().insert(definition.kind.clone(), (definition, execute));
}

pub fn register<T: RegisteredEntry>() {
    add::<T>(None);
}

pub fn register_triggerable<T: Triggerable + Send + 'static>() {
    add::<T>(Some(|entry, interaction| {
        Box::pin(async move {
            let entry = T::read(entry.root())?;
            entry.execute(interaction).await
        })
    }));
}

#[must_use]
pub fn is_active(kind: &str) -> bool {
    ACTIVE.load().contains(kind)
}

struct Runtime;

impl extension::Handler for Runtime {
    async fn register(&self) -> Result<Vec<EntryDefinition>, String> {
        Ok(REGISTRY.lock().values().map(|(definition, _)| definition.clone()).collect())
    }

    async fn unregister(&self) -> Result<(), String> {
        ACTIVE.store(Arc::default());

        let tasks = mem::take(&mut *TASKS.lock());

        for handle in tasks.into_values() {
            handle.abort();
        }

        Ok(())
    }

    async fn active_kinds(&self, kinds: Vec<String>) -> Result<(), String> {
        ACTIVE.store(Arc::new(kinds.into_iter().collect()));

        Ok(())
    }

    async fn trigger_entry(&self, trigger: Trigger) -> Result<(), String> {
        let Trigger { entry, interaction, task } = trigger;

        let execute = REGISTRY
            .lock()
            .get(&entry.kind)
            .ok_or_else(|| format!("unknown entry kind `{}`", entry.kind))?
            .1
            .ok_or_else(|| format!("entry kind `{}` is not triggerable", entry.kind))?;

        let (execution, handle) = abortable(execute(entry, interaction));
        TASKS.lock().insert(task.clone(), handle);

        let result = execution.await;
        TASKS.lock().swap_remove(&task);

        result.unwrap_or_else(|_| Err(format!("task `{task}` canceled")))
    }

    async fn cancel(&self, task: String) -> Result<(), String> {
        let handle = TASKS
            .lock()
            .get(&task)
            .cloned()
            .ok_or_else(|| format!("unknown task `{task}`"))?;

        handle.abort();

        Ok(())
    }
}

pub async fn handle(sender: &str, message: &[u8]) -> Result<Vec<u8>, String> {
    if sender != COMPUTER {
        return Err(format!("`{sender}` is not Computer."));
    }

    extension::serve(&Runtime, message).await
}

#[macro_export]
macro_rules! handle {
    ($sender:expr, $message:expr) => {
        $crate::ipc::handle(&$sender, &$message).await
    };
}