use std::time::Duration;

use dioxus::prelude::*;
use dioxus_primitives::{
    ContentSide,
    hover_card::{HoverCard, HoverCardContent, HoverCardTrigger},
};
use dioxus_timers::use_debounce;

use crate::components::icon::Icon;

#[css_module("assets/style/header/dropdown.css")]
struct Styles;

#[component]
pub fn Dropdown(
    icon: &'static str,
    label: &'static str,
    #[props(default)] pinned: bool,
    children: Element,
) -> Element {
    let mut hovered = use_signal(|| false);
    let mut leave = use_debounce(Duration::from_millis(50), move |()| hovered.set(false));

    rsx! {
        HoverCard {
            class: Styles::root,
            open: Some(hovered() || pinned),
            on_open_change: move |value| {
                leave.cancel();
                if value {
                    hovered.set(true);
                } else {
                    leave.action(());
                }
            },

            HoverCardTrigger { class: Styles::trigger,
                Icon { name: icon }
                span { "{label}" }
            }

            HoverCardContent { class: Styles::popup, side: ContentSide::Bottom, {children} }
        }
    }
}