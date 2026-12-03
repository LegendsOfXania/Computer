mod connection;
mod editor;
mod header;
mod inspector;
mod search;
pub mod utils;

use dioxus::document::Link;
use dioxus::prelude::*;
use dioxus_i18n::{prelude::*, unic_langid::langid};

use crate::{
    actions::Actions,
    components::{
        connection::Connection,
        editor::Editor,
        header::Header,
        search::Search,
        utils::toast::{ToastProvider, Toasts},
    },
    state::{ConnectionStatus, app::AppState, ui::UiState},
    ws::Client,
};

const FAVICON: Asset = asset!("assets/favicon.ico");
#[component]
pub fn Panel() -> Element {
    use_init_i18n(|| {
        let lang = js_sys::Reflect::get(&js_sys::global(), &"navigator".into())
            .and_then(|n| js_sys::Reflect::get(&n, &"language".into()))
            .ok()
            .and_then(|l| l.as_string())
            .unwrap_or_default();

        let initial = match lang.split('-').next() {
            Some("fr") => langid!("fr-FR"),
            _ => langid!("en-US"),
        };

        I18nConfig::new(initial)
            .with_fallback(langid!("en-US"))
            .with_locale(Locale::new_static(
                langid!("en-US"),
                include_str!("../../assets/locale/en-US.ftl"),
            ))
            .with_locale(Locale::new_static(
                langid!("fr-FR"),
                include_str!("../../assets/locale/fr-FR.ftl"),
            ))
    });

    rsx! {
        Stylesheet { href: asset!("/assets/style/main.scss") }
        Link { rel: "icon", href: FAVICON }

        ToastProvider { Shell {} }
    }
}

#[component]
fn Shell() -> Element {
    let (app, ui, client, toast) = (
        use_context::<AppState>(),
        use_context::<UiState>(),
        use_context::<Client>(),
        use_context::<Toasts>(),
    );

    use_context_provider(|| Actions::new(app, ui, client, toast));

    let status = app.status.read().clone();

    rsx! {
        if status == ConnectionStatus::Connected {
            Header {}
            Editor {}

            if let Some(request) = ui.get_search() {
                Search { request }
            }
        } else {
            Connection { status }
        }
    }
}
