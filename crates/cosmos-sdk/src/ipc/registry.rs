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

type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;
pub type Execute = fn(ModelEntry, Interaction) -> BoxFuture<Result<(), String>>;
type Entries = IndexMap<&'static str, &'static Registration>;

pub struct Registration {
    pub kind: &'static str,
    pub definition: fn() -> EntryDefinition,
}

pub struct Capability(pub fn(&mut Capabilities));

#[derive(Default)]
pub struct Capabilities {
    pub executors: IndexMap<&'static str, Execute>,
}

inventory::collect!(Registration);
inventory::collect!(Capability);

static ENTRIES: LazyLock<Result<Entries, String>> =
    LazyLock::new(|| index(inventory::iter::<Registration>));

static CAPABILITIES: LazyLock<Capabilities> = LazyLock::new(|| {
    let mut capabilities = Capabilities::default();

    for Capability(install) in inventory::iter::<Capability> {
        install(&mut capabilities);
    }

    capabilities
});

static ACTIVE: LazyLock<ArcSwap<IndexSet<String>>> = LazyLock::new(ArcSwap::default);
static TASKS: LazyLock<Mutex<IndexMap<String, AbortHandle>>> = LazyLock::new(Mutex::default);

fn index(
    registrations: impl IntoIterator<Item = &'static Registration>,
) -> Result<Entries, String> {
    let mut entries = Entries::new();

    for registration in registrations {
        if entries.insert(registration.kind, registration).is_some() {
            return Err(format!(
                "entry kind `{}` is registered twice",
                registration.kind
            ));
        }
    }

    Ok(entries)
}

fn entries() -> Result<&'static Entries, String> {
    ENTRIES.as_ref().map_err(Clone::clone)
}

pub(super) fn validate() -> Result<(), String> {
    entries().map(|_| ())
}

pub(super) fn definitions() -> Result<Vec<EntryDefinition>, String> {
    Ok(entries()?
        .values()
        .map(|registration| (registration.definition)())
        .collect())
}

fn executor(kind: &str) -> Result<Execute, String> {
    if !entries()?.contains_key(kind) {
        return Err(format!("unknown entry kind `{kind}`"));
    }

    CAPABILITIES
        .executors
        .get(kind)
        .copied()
        .ok_or_else(|| format!("entry kind `{kind}` is not triggerable"))
}

#[must_use]
pub fn is_active(kind: &str) -> bool {
    ACTIVE.load().contains(kind)
}

pub(super) fn set_active(kinds: Vec<String>) {
    ACTIVE.store(Arc::new(kinds.into_iter().collect()));
}

pub(super) async fn run_task(
    task: String,
    entry: ModelEntry,
    interaction: Interaction,
) -> Result<(), String> {
    let execute = executor(&entry.kind)?;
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