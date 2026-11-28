use std::{
    mem,
    pin::Pin,
    sync::{Arc, LazyLock},
};

use arc_swap::ArcSwap;
use computer_model::{Entry as ModelEntry, EntryDefinition, Interaction};
use futures_util::future::{AbortHandle, abortable};
use indexmap::{IndexMap, IndexSet};
use parking_lot::Mutex;

use crate::{RegisteredEntry, primitives::trigger::Triggerable};

type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;
type Execute = fn(ModelEntry, Interaction) -> BoxFuture<Result<(), String>>;

struct EntrySpec {
    definition: EntryDefinition,
    execute: Option<Execute>,
}

type Registry = IndexMap<String, EntrySpec>;

static REGISTRY: LazyLock<Mutex<Registry>> = LazyLock::new(Mutex::default);
static ACTIVE: LazyLock<ArcSwap<IndexSet<String>>> = LazyLock::new(ArcSwap::default);
static TASKS: LazyLock<Mutex<IndexMap<String, AbortHandle>>> = LazyLock::new(Mutex::default);

fn add<T: RegisteredEntry>(execute: Option<Execute>) {
    let definition = T::definition();

    REGISTRY.lock().insert(
        definition.kind.clone(),
        EntrySpec {
            definition,
            execute,
        },
    );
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

pub(super) fn definitions() -> Vec<EntryDefinition> {
    REGISTRY
        .lock()
        .values()
        .map(|spec| spec.definition.clone())
        .collect()
}

pub(super) fn set_active(kinds: Vec<String>) {
    ACTIVE.store(Arc::new(kinds.into_iter().collect()));
}

pub(super) fn lookup_executor(kind: &str) -> Result<Execute, String> {
    let registry = REGISTRY.lock();
    let spec = registry
        .get(kind)
        .ok_or_else(|| format!("unknown entry kind `{kind}`"))?;

    spec.execute
        .ok_or_else(|| format!("entry kind `{kind}` is not triggerable"))
}

pub(super) async fn run_task(
    task: String,
    entry: ModelEntry,
    interaction: Interaction,
) -> Result<(), String> {
    let execute = lookup_executor(&entry.kind)?;
    let (execution, handle) = abortable(execute(entry, interaction));

    TASKS.lock().insert(task.clone(), handle);

    let result = execution.await;
    TASKS.lock().swap_remove(&task);

    result.unwrap_or_else(|_| Err(format!("task `{task}` canceled")))
}

pub(super) fn cancel_task(task: &str) -> Result<(), String> {
    let handle = TASKS
        .lock()
        .get(task)
        .cloned()
        .ok_or_else(|| format!("unknown task `{task}`"))?;

    handle.abort();

    Ok(())
}

pub(super) fn reset() {
    ACTIVE.store(Arc::default());

    let tasks = mem::take(&mut *TASKS.lock());

    for handle in tasks.into_values() {
        handle.abort();
    }
}
