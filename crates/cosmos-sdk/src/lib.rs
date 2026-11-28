extern crate self as cosmos_sdk;

pub mod entry;
pub mod field;
pub mod ipc;
pub mod primitives;

pub use computer_model;
pub use computer_model::{
    EntryDefinition, FieldKind, FieldNode, Fire, Interaction, Node, Value, id,
};
pub use cosmos_sdk_macro::{Entry, Field, entry, tags};
pub use entry::{Entry, RegisteredEntry, Taggable};
pub use field::Field;

#[doc(hidden)]
pub mod __private {
    pub use crate::field::{define, define_struct, expect_struct, member};
}

pub mod prelude {
    pub use crate::id::EntryId;
    pub use crate::ipc::{
        connect, fire_event, handle, is_active, load, register, register_triggerable, unload,
    };
    pub use crate::primitives::{
        event::{CancelableEventEntry, EventEntry},
        trigger::{ActionEntry, TriggerEntry, Triggerable},
    };
    pub use crate::{Entry, Field, Fire, Interaction, RegisteredEntry, entry, tags};
}