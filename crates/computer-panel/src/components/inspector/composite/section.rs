use dioxus::prelude::*;
use dioxus_primitives::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

use crate::components::icon::Icon;

#[css_module("/assets/style/inspector/section.css")]
struct Styles;

#[component]
pub fn Section(
    title: String,
    #[props(default)] count: Option<usize>,
    #[props(default)] actions: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        Collapsible { class: Styles::section, default_open: true, keep_mounted: false,
            div { class: Styles::head,
                CollapsibleTrigger { class: Styles::trigger,
                    span { class: Styles::chevron, Icon { name: "chevron-right" } }
                    span { class: Styles::title, "{title}" }
                    if let Some(count) = count {
                        span { class: Styles::count, "{count}" }
                    }
                }
                {actions}
            }
            CollapsibleContent { class: Styles::body, {children} }
        }
    }
}