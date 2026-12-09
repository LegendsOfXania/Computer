use dioxus::prelude::*;

const ICONS: Asset = asset!("assets/icons/");

#[component]
pub fn Icon(
    #[props(default = "close")]
    name: &'static str,
) -> Element {
    rsx! {
        span {
            class: "icon",
            style: "mask-image: url({ICONS}{name}.svg);",
        }
    }
}