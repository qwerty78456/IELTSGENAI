use crate::Route;
use dioxus::prelude::*;

use super::exam::{ExamState, SaveStatusPanel};
use super::home::HomeState;
use crate::application::voices::voice_catalogue;
use crate::ui::components::key_setup::{KeySetup, KeyStatusCtx};
use crate::ui::components::voices::VoiceCatalogueCtx;
use crate::ui::save_queue::SaveQueue;

const NAVBAR_CSS: Asset = asset!("/assets/styling/navbar.css");

/// Rendered on every page; hosts the router outlet. Both pages' states live
/// here (the part page's `HomeState`, the exam draft with its save queue) so
/// that moving between pages drops neither a running part nor a running
/// exam, and so do the voice catalogue, loaded once for both pages, and the
/// API key statuses, kept up to date by `KeySetup`.
#[component]
pub fn Navbar() -> Element {
    let saves = use_context_provider(|| Signal::new(SaveQueue::default()));
    use_context_provider(|| Signal::new(ExamState::with_queue(saves)));
    use_context_provider(|| Signal::new(HomeState::default()));
    let catalogue = use_resource(|| async { voice_catalogue().await.map_err(|e| e.to_string()) });
    use_context_provider(|| VoiceCatalogueCtx(catalogue));
    use_context_provider(|| KeyStatusCtx(Signal::new(None)));

    rsx! {
        document::Link { rel: "stylesheet", href: NAVBAR_CSS }

        div {
            id: "navbar",
            Link {
                to: Route::Home {},
                "Listening Exam Generator"
            }
            Link {
                to: Route::Home {},
                "One part"
            }
            Link {
                to: Route::ExamView {},
                "Whole exam"
            }
            span { class: "nav-version", "v{env!(\"CARGO_PKG_VERSION\")}" }
        }

        KeySetup {}
        SaveStatusPanel {}

        Outlet::<Route> {}
    }
}

/// Collapsible diagnostics box for alpha testers: displays non-secret run
/// identifiers and errors, with one-click clipboard copy.
#[component]
pub fn DebugInfoBox(text: String) -> Element {
    let mut copied = use_signal(|| false);
    let mut mounted = use_signal(|| false);
    use_effect(move || mounted.set(true));

    let displayed = if mounted() {
        format!("{text}\ntime: {}", crate::ui::clock::now_stamp().label())
    } else {
        text.clone()
    };

    rsx! {
        details { class: "preview debug-info",
            summary { "Debug info (v{env!(\"CARGO_PKG_VERSION\")})" }
            div { class: "editor-actions",
                button {
                    class: "edit-task-button",
                    onclick: move |_| {
                        let payload = format!("{text}\ntime: {}", crate::ui::clock::now_stamp().label());
                        copied.set(true);
                        spawn(async move {
                            if let Ok(escaped) = serde_json::to_string(&payload) {
                                let _ = document::eval(&format!(
                                    "navigator.clipboard?.writeText({escaped});"
                                ))
                                .await;
                            }
                            crate::ui::jobs::sleep_ms(2_000).await;
                            copied.set(false);
                        });
                    },
                    if copied() { "Copied" } else { "Copy debug info" }
                }
            }
            pre { class: "script-content", "{displayed}" }
        }
    }
}
