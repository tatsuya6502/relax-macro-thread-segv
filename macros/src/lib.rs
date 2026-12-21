//! A function-like proc macro that starts a background thread and returns at once.
//!
//! The thread keeps running after the macro call has returned, as the blocking-pool
//! thread of a Tokio runtime kept in a `static` does (sqlx's `query!` macros keep one
//! to cache their database connection).

use proc_macro::TokenStream;
use std::time::Duration;

#[proc_macro]
pub fn start_background_thread(_input: TokenStream) -> TokenStream {
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_millis(10));
    });
    TokenStream::new()
}
