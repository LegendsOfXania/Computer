use dioxus::prelude::*;
use dioxus_i18n::tid;

use crate::state::ConnectionStatus;

#[component]
pub fn Connection(status: ConnectionStatus) -> Element {
    let class = match status {
        ConnectionStatus::Reconnecting(_) => "connection-screen connection-screen--reconnecting",
        ConnectionStatus::Failed(_) => "connection-screen connection-screen--failed",
        _ => "connection-screen",
    };

    let (title, message, detail) = match status {
        ConnectionStatus::Connecting => (
            tid!("connection-connecting-title"),
            tid!("connection-connecting-message"),
            String::new(),
        ),
        ConnectionStatus::Reconnecting(n) => (
            tid!("connection-reconnecting-title"),
            tid!("connection-reconnecting-message"),
            format!("{} {n}", tid!("connection-attempt")),
        ),
        ConnectionStatus::Failed(reason) => (
            tid!("connection-failed-title"),
            tid!("connection-failed-message"),
            reason.to_string(),
        ),
        _ => return rsx! {},
    };

    rsx! {
        main { class,
            svg {
                class: "connection-logo",
                view_box: "0 0 400 400",
                "aria-hidden": "true",

                ellipse { cx: "200", cy: "200", rx: "45", ry: "185", stroke_width: "4", transform: "rotate(22 200 200)" }
                ellipse { cx: "200", cy: "200", rx: "28", ry: "75", stroke_width: "1.5" }
                ellipse { cx: "200", cy: "200", rx: "150", ry: "36", stroke_width: "3", transform: "rotate(14 200 200)" }
                ellipse { cx: "200", cy: "200", rx: "108", ry: "26", stroke_width: "2", transform: "rotate(17 200 200)" }

                path {
                    class: "connection-star",
                    d: "M200 180Q203 197 220 200Q203 203 200 220Q197 203 180 200Q197 197 200 180Z",
                }
            }

            div { class: "connection-status",
                h1 { "{title}" }
                p { class: "connection-message", "{message}" }
                p { class: "connection-detail", "{detail}" }
            }
        }
    }
}