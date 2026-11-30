# Create Entries

This page defines what makes an entry and how you declare one. The two roles an entry can have are covered in [Action Entry](action.md) and [Event Entry](event.md).

## Entries and kinds

You do not write entries, you write **kinds**. A kind is a struct, and each field of the struct is one thing the designer fills in. When a designer creates an entry in the panel, they pick a kind, and the entry that results is an instance of it. When Computer later needs your extension to run that entry, the SDK builds a value of your struct from what the designer stored.

A kind has:

- a `kind` name, the unique identifier of the kind;
- an `icon` and a `color`, which the panel uses to recognize entries of that kind;
- a `version`, the version of the definition; (does nothing at the moment)
- its fields, which come from the struct and from the pieces it is built on;
- its tags, which say what the entries of the kind are.

Every entry also has a **name**, chosen by the designer. It belongs to all entries and is built in, so you never declare it, and a field called `name` is refused.

## Declaring a kind

A kind is a struct with named fields and no generics, annotated with `#[entry]`.

```rust,ignore
#[entry(kind = "send_message_action", icon = "message", color = "#4aa3ff", version = 1)]
#[tags(Triggerable)]
pub struct SendMessageActionEntry {
    #[base]
    base: ActionEntry,
    message: String,
    action_bar: bool,
}
```

The `kind` is a string that identifies the kind inside your extension. You write it without any prefix: Computer stores it under the name of your extension, so two extensions can each declare a `send_message_action` without clashing. Inside one extension the kinds must all be different, and `load` fails if two are the same.

The `icon` is the name of an icon of the panel's icon set, such as `message` or `gift`. The `color` is any CSS color. Both only change how the panel draws the entry. See [here](https://github.com/LegendsOfXania/Computer/tree/main/crates/computer-panel/assets/icons) for all the icons available.

The `version` is a whole number that starts at 1. Raise it whenever you change the fields of a kind that designers already use.

`icon`, `color` and `version` can only be given together with a `kind`. The struct is made `Default` by `#[entry]`, so you must not derive `Default` yourself, and every field must be one of the [supported types](../fields.md).

> **An entry is only data.** The SDK builds your struct from what the panel stored, each time it is needed, and discards it afterwards. Anything you put in it is lost.

## Pieces

You almost never declare a kind from nothing. Computer provides some pieces, and a kind is built on one of them with a field marked `#[base]`. What you get from the piece is its fields and its tags.

`TriggerEntry` is the piece underneath the others. It has a single field, `triggers`, the list of entries to run next, and the tag `trigger`. It has no kind, so it is never shown in the panel, and you will rarely use it directly.

`ActionEntry` is built on `TriggerEntry` and adds the tags `sequence` and `action`. It is the piece for entries that do something when Computer triggers them.

`EventEntry` is built on `TriggerEntry` and adds the tag `event`. It is the piece for entries that the game starts, and that an extension fires.

`CancelableEventEntry` is built on `EventEntry`, adds the tag `cancelable_event`, and adds a `cancel` field of type `bool`. It is an event whose game counterpart can be canceled.

## Building your own pieces

An `#[entry]` with no `kind` is not shown in the panel and cannot be created by a designer: it is a piece, meant to be used as a `#[base]`. This is how you share fields between several kinds, and it is also how the pieces of Computer are made.

```rust,ignore
#[entry]
pub struct MessageEntry {
    #[base]
    base: ActionEntry,
    message: String,
}

#[entry(kind = "send_message_action", icon = "message", color = "#4aa3ff")]
#[tags(Triggerable)]
pub struct SendMessageActionEntry {
    #[base]
    base: MessageEntry,
    action_bar: bool,
}

#[entry(kind = "announce_action", icon = "megaphone", color = "#f05b62")]
#[tags(Triggerable)]
pub struct AnnounceActionEntry {
    #[base]
    base: MessageEntry,
    times: u32,
}
```

Both kinds have the fields `triggers` and `message`, followed by their own. The fields of a base always come first, in the order of the definition. There is no inheritance: a piece only contributes its fields and its tags.

## Tags

A tag is a short text that states what an entry is. Computer and the panel use tags to know where an entry fits, so there is no hierarchy of types to maintain: an entry is whatever its tags say.

The tags of a kind are those of its `#[base]`, followed by those of the struct itself, without duplicates. `SendMessageActionEntry` above has `trigger`, `sequence`, `action` and `triggerable`: the first three come from `ActionEntry`, through `MessageEntry`, and the last one from `Triggerable`.

You add tags to the struct with `#[tags]`. A text adds that text as a tag, and the name of a trait adds the tags of the trait *and* gives your kind the behavior of the trait. `Triggerable`, which makes a kind runnable, is the only trait for now.

```rust,ignore
#[tags(Triggerable, "my_tag")]
```