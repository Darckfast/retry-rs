//! A Simple and unaltered retry crate for both sync and async Rust
//!
//!## Getting started
//!```toml
//![dependencies]
//!retriable = { version = "0.1.0" }
//!```
//!<div class="warning">Both the return type and error type are unaltered from the original function</div>
//!
//!## Example
//!### Sync
//!```rust
//!use retriable::retry::Retry;
//!use std::time::Duration;
//!
//!let max_retries = 3;
//!let back_off = Duration::from_secs(3);
//!let retry = Retry::new(max_retries, back_off);
//!
//!match retry
//! .this(|| -> Result<&str, ()> { Ok("result of my function") }) {
//!     Ok(result) => {
//!         // handle the result of your function
//!     },
//!     Err(err) => {
//!         // handle the error
//!     }
//! }
//! ```
//!
//! ### Async
//!
//!```toml
//![dependencies]
//!retriable = { version = "0.1.0", features = ["async"] }
//!```
//!
//!```rust,ignore
//!use retriable::retry::Retry;
//!use std::time::Duration;
//!
//!let max_retries = 3;
//!let back_off = Duration::from_secs(3);
//!let retry = Retry::new(max_retries, back_off);
//!
//!match retry
//! .this_async(async || -> Result<&str, ()> { Ok("result of my function") }).await {
//!     Ok(result) => {
//!         // handle the result of your function
//!     },
//!     Err(err) => {
//!         // handle the error
//!     }
//! }
//! ```

pub mod retry;
