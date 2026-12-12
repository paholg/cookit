mod client;

fn main() {
    // Register the platform client. Everything else lives in `ui`.
    ui::initialize_client(Box::new(client::WebClient));

    // Route wasm Rust panics to `console.error` with a real stack trace.
    // Without this the browser swallows them silently.
    #[cfg(feature = "web")]
    console_error_panic_hook::set_once();

    #[cfg(not(feature = "server"))]
    dioxus::launch(ui::App);

    #[cfg(feature = "server")]
    server::serve(ui::App)
}
