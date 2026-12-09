use dioxus::prelude::*;
use dioxus_stores::ReadStore;

mod state;
mod net;
mod components;

use state::{app::App, ui::Ui};

fn main() {
    launch(|| {
        let app = use_store(App::default);
        let ui = use_store(Ui::default);

        use_context_provider(|| net::ws::use_ws(app));
        use_context_provider(|| ReadStore::from(app));
        use_context_provider(|| ui);

        rsx! {}
    });
}