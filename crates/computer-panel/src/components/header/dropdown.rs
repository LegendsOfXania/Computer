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
    index: usize,
    icon: &'static str,
    label: &'static str,
    #[props(default)] pinned: bool,
    children: Element,
) -> Element {
    let mut active = use_context::<Signal<Option<usize>>>();
    let mut leave = use_debounce(Duration::from_millis(50), move |()| {
        if active() == Some(index) {
            active.set(None);
        }
    });

    let current = active();
    let open = current == Some(index) || (pinned && current.is_none());
    let hidden = current.is_some() && current != Some(index);

    rsx! {
        HoverCard {
            class: Styles::root,
            open: Some(open),
            on_open_change: move |value| {
                leave.cancel();
                if value {
                    active.set(Some(index));
                } else {
                    leave.action(());
                }
            },

            HoverCardTrigger {
                class: Styles::trigger,
                onmousedown: move |event: MouseEvent| event.prevent_default(),

                Icon { name: icon }
                span { "{label}" }
            }

            HoverCardContent {
                class: Styles::popup,
                side: ContentSide::Bottom,
                style: if hidden { "display: none" } else { "" },
                {children}
            }
        }
    }
}
