use dioxus::prelude::*;
use dioxus_primitives::{
    ContentSide,
    hover_card::{HoverCard, HoverCardContent, HoverCardTrigger},
};

use crate::components::action::use_actions;

#[css_module("/assets/style/header/header.css")]
struct Styles;

#[component]
pub fn Header() -> Element {
    let actions = use_actions();

    rsx! {
        header { class: Styles::header,
            nav {
                a {
                    class: Styles::item,
                    href: "https://legendsofxania.github.io/Computer/docs/",
                    target: "_blank",
                    "Doc"
                }

                HoverCard { class: Styles::popover,
                    HoverCardTrigger { class: Styles::item, "Library" }
                    HoverCardContent { class: Styles::popup, side: ContentSide::Bottom }
                }

                HoverCard { class: Styles::popover,
                    HoverCardTrigger { class: Styles::item, "Search" }
                    HoverCardContent { class: Styles::popup, side: ContentSide::Bottom }
                }
            }

            button {
                class: Styles::push,
                onclick: move |_| {
                    spawn(async move { actions.push().await });
                },
                "Push"
            }
        }
    }
}

//todo font & i18n