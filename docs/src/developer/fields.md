# Fields

A field is one value that a designer fills in on an entry. It has a name, which is the name of the struct field, and a type, which decides what the panel offers: a text box, a switch, a list. When your code runs, the fields hold what the designer typed, already in the Rust type you declared.

The fields of an entry are those of its `#[base]` pieces, followed by those of its own struct.

## Types

A field can have any of the types below. They combine freely, so `Vec<Option<String>>` is a list of texts that can each be left empty.

| Type | What the designer sees |
| --- | --- |
| `String` | a text |
| `bool` | a switch |
| `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32` | a whole number |
| `f32`, `f64` | a decimal number |
| `EntryId` | a pick of another entry |
| `Option<T>` | the same as `T`, that may stay empty |
| `Vec<T>` | a list of `T` |
| `HashSet<T>` | a list of `T` where order does not matter, and each value appears once |
| `HashMap<K, V>` | a list of pairs, one `K` and one `V` each |
| a struct that derives `Field` | a group of fields |

When a whole number is read, it is checked against the type you chose: a value of 300 in a `u8` makes the read fail with an error.

## Groups of fields

When several values belong together, declare a struct that derives `Field`. Its fields can have any type of the table above, including other groups. The panel shows the group as one field, and a list of groups as a list where each item holds all the members.

`Field` also implements `Default` for the struct, so do not derive `Default` yourself.

## Links to other entries

An `EntryId` field holds a reference to another entry that the designer picked. It is meant for links that belong to your entry, such as a destination or the next quest. The entries to run next already have their own place in `triggers`, which every action and event inherits, so you do not declare them.

## Hints for the panel

A field can carry hints about how it should be displayed, as `("key", "value")` pairs of text, with `#[flags]`.

```rust,ignore
#[flags(("multiline", "true"))]
announcement: Option<String>,
```

`#[flags]` works on the fields of an entry and on the fields of a group. Several pairs can be given. `Option<T>` adds the hint `("optional", "true")` for you. No hint changes how the panel behaves yet: they are stored in the definition so that display options can be added later, without changing the entries that are already written.

## A complete example

This action gives rewards to a player. It uses a group, a list, an optional text with a hint, and a link to another entry.

```rust,ignore
#[derive(Field)]
pub struct Reward {
    item: String,
    amount: u32,
}

#[entry(kind = "give_rewards_action", icon = "gift", color = "#45ba82")]
#[tags(Triggerable)]
pub struct GiveRewardsActionEntry {
    #[base]
    base: ActionEntry,
    #[flags(("multiline", "true"))]
    announcement: Option<String>,
    rewards: Vec<Reward>,
    next_quest: Option<EntryId>,
}

impl Triggerable for GiveRewardsActionEntry {
    async fn execute(self, interaction: Interaction) -> Result<()> {
        // get the player from the interaction

        if let Some(announcement) = &self.announcement {
            player.send_system_message(TextComponent::text(announcement), false);
        }

        for reward in &self.rewards {
            let line = format!("You received {} {}", reward.amount, reward.item);
            player.send_system_message(TextComponent::text(&line), false);
        }

        Ok(())
    }
}
```