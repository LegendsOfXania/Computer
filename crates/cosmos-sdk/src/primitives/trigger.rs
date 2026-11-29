use crate::{__private::Capabilities, Interaction, RegisteredEntry};
use computer_model::id::EntryId;
use cosmos_sdk_macro::{entry, tags};

#[entry]
#[tags("trigger")]
pub struct TriggerEntry {
    pub triggers: Vec<EntryId>,
}

#[tags("triggerable")]
pub trait Triggerable: RegisteredEntry {
    fn execute(self, interaction: Interaction) -> impl Future<Output = Result<(), String>> + Send;

    #[doc(hidden)]
    fn __cosmos_sdk_install(capabilities: &mut Capabilities)
    where
        Self: Sized + Send + 'static,
    {
        capabilities
            .executors
            .insert(Self::KIND, |entry, interaction| {
                Box::pin(async move {
                    let entry = Self::read(entry.root())?;
                    entry.execute(interaction).await
                })
            });
    }
}

#[entry]
#[tags("sequence", "action")]
pub struct ActionEntry {
    #[base]
    pub base: TriggerEntry,
    //todo criteria and modifiers
}