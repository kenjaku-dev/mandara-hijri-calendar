//! Hijri & Gregorian Calendar plugin for Mandara Shell.
//!
//! Pure calculation and localization modules remain host-independent so
//! `cargo test --lib` runs natively without a WebAssembly runtime.

pub mod calendar;
pub mod events;
pub mod i18n;

#[cfg(target_arch = "wasm32")]
mod wasm_plugin {
    wit_bindgen::generate!({ world: "plugin", path: "wit" });

    use mandara::plugin::platform::HostInfo;
    use mandara::plugin::types::Palette;
    use mandara::plugin::ui::{Context, Event, Hit, View};

    struct Plugin;

    impl Guest for Plugin {
        fn negotiate(_host: HostInfo) -> Vec<String> {
            vec!["ui.layout".into()]
        }

        fn init() -> Result<(), String> {
            Ok(())
        }

        fn render(_theme: Palette, _context: Context) -> Option<View> {
            None
        }

        fn on_event(_event: Event) {}

        fn refresh_ms() -> u32 {
            60_000
        }

        fn launcher_query(_provider: String, _query: String, _limit: u32) -> Vec<Hit> {
            Vec::new()
        }

        fn on_call(_caller: String, _operation: String, _payload: String) -> Result<String, String> {
            Err("no operations".into())
        }
    }

    export!(Plugin);
}
