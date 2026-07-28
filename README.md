<p align="center">
  <a href="https://darckfast.com/docs/retry-rs">
    <img alt="durable-rusty-limiter" src=".github/images/retry-rs.webp">
    <h1 align="center">retry-rs</h1>
  </a>
</p>

A Simple and unaltered retry crate for both sync and async Rust

## Getting started

```toml
[dependencies]
retry-rs = { version = "0.1.0" }
```
>[!TIP]
>Both the return type and error type are unaltered from the original function

```rust
use retry_rs::retry::Retry;
use std::time::Duration;

let max_retries = 3;
let back_off = Duration::from_secs(3);
let retry = Retry::new(max_retries, back_off);

match retry
    .this(|| -> Result<&str, ()> { Ok("my unique error") }) {
        Ok(result) => {
            // handle the result of your function
        },
        Err(err) => {
            // handle the error
        }
    }
```
