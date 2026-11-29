extern crate self as cosmos_sdk;

pub mod entry;
pub mod field;
pub mod ipc;
pub mod primitives;
mod listener;

pub use computer_model;
pub use computer_model::{EntryDefinition, FieldKind, FieldNode, Interaction, Node, Value, id};
pub use cosmos_sdk_macro::{Entry, Field, entry, entry_listener, tags};
pub use entry::{Entry, RegisteredEntry, Taggable};
pub use field::Field;
pub use listener::listen;

#[doc(hidden)]
pub mod __private {
    pub use crate::field::{define, define_struct, expect_struct, member};
    pub use crate::ipc::registry::{Capabilities, Capability, Registration};
    pub use crate::listener::Listener;
    pub use inventory;
}

pub mod prelude {
    pub use crate::id::EntryId;
    pub use crate::ipc::{connect, fire, handle, is_active, load, unload};
    pub use crate::primitives::{
        event::{CancelableEventEntry, EventEntry},
        trigger::{ActionEntry, TriggerEntry, Triggerable},
    };
    pub use crate::{
        Entry, Field, Interaction, RegisteredEntry, entry, entry_listener, listen, tags,
    };
}