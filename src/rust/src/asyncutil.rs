// Use a tokio runtime so we can use reqwest async and thus make it work in webR
// https://extendr.rs/development/tokio/

use std::sync::OnceLock;
use tokio::runtime::{Builder, Runtime};

// Initialize a shared tokio runtime for the package
static TOKIO_RUNTIME: OnceLock<Runtime> = OnceLock::new();

// Helper function to get a tokio runtime
pub(crate) fn get_async_runtime() -> &'static Runtime {
    TOKIO_RUNTIME.get_or_init(|| {
        // we're not actually trying to be async, and we need to use the current thread for wasm
        Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("Failed to create tokio runtime")
    })
}
