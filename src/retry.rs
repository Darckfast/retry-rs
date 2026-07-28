use std::{ops::Mul, thread, time::Duration};

#[cfg(feature = "async")]
use smol;

/// Retry contained struct for running retryable functions
pub struct Retry {
    /// The maximum amount of attempts that a function should be called if they return error before
    /// returning the error itself.
    max_tries: u32,

    /// Back off duration between each attempt. The back-off is multiplied by the current attempt
    /// E.g.
    ///
    /// First attempt = back_off * 1;
    /// Second attempt = back_off * 2;
    ///
    /// And so on.
    back_off: Duration,
}

impl Retry {
    /// Creates a new Retry instance with custom params
    pub fn new(max_tries: u32, back_off: Duration) -> Self {
        Self {
            max_tries,
            back_off,
        }
    }

    /// Creates a Retry instance with the following defaults
    /// `max_retris` = 3
    /// `back_off` = 3 seconds
    pub fn default() -> Self {
        Self {
            max_tries: 3,
            back_off: Duration::from_secs(3),
        }
    }

    /// Calls the closure
    /// - If it succeededs -> returns the original result
    /// - It if fails -> waits `back_off` * the current attempt, and then tries again
    ///
    /// If all attempts result in failure, the last original error is returned
    pub fn this<F, R, E>(&self, mut function: F) -> Result<R, E>
    where
        F: FnMut() -> Result<R, E>,
    {
        let mut err: E;
        let mut retries = 0;
        loop {
            retries += 1;
            match function() {
                Ok(v) => return Ok(v),
                Err(e) => {
                    err = e;
                    thread::sleep(self.back_off.mul(retries));
                }
            };

            if retries >= self.max_tries {
                break;
            }
        }

        Err(err)
    }

    /// Calls the async closure
    /// - If it succeeded -> returns the original result
    /// - It if fails -> waits `back_off` * the current attempt, and then tries again
    ///
    /// If all attempts result in failure, the last original error is returned
    #[cfg(feature = "async")]
    pub async fn this_async<F, Fut, R, E>(&self, mut function: F) -> Result<R, E>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<R, E>>,
    {
        let mut err: E;
        let mut retries = 0;
        loop {
            retries += 1;
            println!("{retries}");
            match function().await {
                Ok(v) => return Ok(v),
                Err(e) => {
                    err = e;
                    smol::Timer::after(self.back_off.mul(retries)).await;
                }
            };

            if retries >= self.max_tries {
                break;
            }
        }

        Err(err)
    }
}

#[cfg(test)]
mod tests {
    use super::Retry;
    use std::time::{Duration, Instant};

    #[test]
    fn should_return_original_error_on_fail() {
        let retry = Retry::new(3, Duration::from_millis(1));

        let err = retry
            .this(|| -> Result<(), &str> { Err("my unique error") })
            .unwrap_err();

        assert_eq!(err, "my unique error");
    }

    #[test]
    fn should_return_result_if_succeeded() {
        let retry = Retry::new(3, Duration::from_millis(1));
        let mut attempts = 0;
        let result = retry
            .this(|| -> Result<&str, &str> {
                attempts += 1;
                if attempts == 2 {
                    Ok("my result")
                } else {
                    Err("error")
                }
            })
            .unwrap();

        assert_eq!(result, "my result");
    }

    #[test]
    fn should_wait_between_retries() {
        let retry = Retry::new(3, Duration::from_millis(100));
        let start = Instant::now();
        let _ = retry
            .this(|| -> Result<&str, &str> { Err("error") })
            .unwrap_err();

        let end = start.elapsed();

        assert!(end >= Duration::from_millis(600));
    }

    #[test]
    #[cfg(feature = "async")]
    fn async_should_return_original_error_on_fail() {
        smol::block_on(async {
            let retry = Retry::new(3, Duration::from_millis(1));

            let err = retry
                .this_async(async || -> Result<(), &str> { Err("my unique error") })
                .await
                .unwrap_err();

            assert_eq!(err, "my unique error");
        })
    }

    #[test]
    #[cfg(feature = "async")]
    fn async_should_return_result_if_succeeded() {
        smol::block_on(async {
            use std::cell::RefCell;

            let retry = Retry::new(3, Duration::from_millis(1));
            let attempts = RefCell::new(0);
            let result = retry
                .this_async(async || -> Result<&str, &str> {
                    let mut attempt = attempts.borrow_mut();
                    *attempt += 1;
                    if *attempt == 2 {
                        Ok("my result")
                    } else {
                        Err("error")
                    }
                })
                .await
                .unwrap();

            assert_eq!(result, "my result");
        })
    }

    #[test]
    #[cfg(feature = "async")]
    fn async_should_wait_between_retries() {
        smol::block_on(async {
            let retry = Retry::new(3, Duration::from_millis(100));
            let start = Instant::now();
            let _ = retry
                .this_async(async || -> Result<&str, &str> { Err("error") })
                .await
                .unwrap_err();

            let end = start.elapsed();

            assert!(end >= Duration::from_millis(600));
        })
    }
}
