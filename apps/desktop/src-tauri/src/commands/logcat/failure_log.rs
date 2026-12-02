//! Repeated failures of one polled operation, logged once and then summarised, so a device that
//! is gone for an hour leaves a handful of lines instead of thousands.

use std::time::{Duration, Instant};

/// How often a failure that keeps happening is mentioned again, with how many times it repeated.
pub(crate) const REPEAT_LOG_EVERY: Duration = Duration::from_secs(60);
/// The longest wait between retries of a failing refresh, which is also the longest a replugged
/// device can wait before its process names come back.
pub(crate) const MAX_RETRY_INTERVAL: Duration = Duration::from_secs(30);

#[derive(Debug, Default)]
pub(crate) struct RepeatedFailure {
    failures: u32,
    unlogged: u32,
    logged_at: Option<Instant>,
}

impl RepeatedFailure {
    /// Failures in a row since the last success.
    pub fn failures(&self) -> u32 {
        self.failures
    }

    /// Counts a failure and returns the line to log, if this one should be logged: the first of a
    /// run, then one summary per [`REPEAT_LOG_EVERY`].
    pub fn failed(&mut self, now: Instant, what: &str, detail: &str) -> Option<String> {
        self.failures = self.failures.saturating_add(1);
        let due = self
            .logged_at
            .map_or(true, |at| now.duration_since(at) >= REPEAT_LOG_EVERY);
        if !due {
            self.unlogged = self.unlogged.saturating_add(1);
            return None;
        }
        let line = if self.failures == 1 {
            format!("{what}{}", suffix(detail))
        } else {
            format!(
                "{what} still failing ({} times since the last report){}",
                self.unlogged + 1,
                suffix(detail)
            )
        };
        self.unlogged = 0;
        self.logged_at = Some(now);
        Some(line)
    }

    /// Clears the run and returns a recovery line when there were failures to recover from.
    pub fn succeeded(&mut self, what: &str) -> Option<String> {
        if self.failures == 0 {
            return None;
        }
        let line = format!("{what} works again after {} failures", self.failures);
        *self = Self::default();
        Some(line)
    }
}

fn suffix(detail: &str) -> String {
    if detail.is_empty() {
        String::new()
    } else {
        format!(": {detail}")
    }
}

/// `base` doubled for each failure in a row, capped at [`MAX_RETRY_INTERVAL`].
pub(crate) fn retry_interval(base: Duration, failures: u32) -> Duration {
    let factor = 1u32 << failures.min(16);
    base.saturating_mul(factor)
        .min(MAX_RETRY_INTERVAL)
        .max(base)
}

#[cfg(test)]
mod tests {
    use super::{retry_interval, RepeatedFailure, MAX_RETRY_INTERVAL, REPEAT_LOG_EVERY};
    use std::time::{Duration, Instant};

    #[test]
    fn logs_the_first_failure_then_one_summary_a_minute() {
        let start = Instant::now();
        let mut failure = RepeatedFailure::default();
        assert_eq!(
            failure
                .failed(start, "process list failed for s1", "")
                .as_deref(),
            Some("process list failed for s1")
        );
        for second in 1..60 {
            let at = start + Duration::from_secs(second);
            assert_eq!(failure.failed(at, "process list failed for s1", ""), None);
        }
        let summary = failure
            .failed(
                start + REPEAT_LOG_EVERY,
                "process list failed for s1",
                "gone",
            )
            .expect("summary");
        assert_eq!(
            summary,
            "process list failed for s1 still failing (60 times since the last report): gone"
        );
        assert_eq!(failure.failures(), 61);
    }

    #[test]
    fn recovery_is_logged_once_and_resets_the_run() {
        let now = Instant::now();
        let mut failure = RepeatedFailure::default();
        assert_eq!(failure.succeeded("clock"), None);
        failure.failed(now, "clock failed", "x");
        failure.failed(now, "clock failed", "x");
        assert_eq!(
            failure.succeeded("clock").as_deref(),
            Some("clock works again after 2 failures")
        );
        assert_eq!(failure.failures(), 0);
        assert_eq!(
            failure.failed(now, "clock failed", "x").as_deref(),
            Some("clock failed: x")
        );
    }

    #[test]
    fn retries_back_off_to_half_a_minute() {
        let base = Duration::from_secs(1);
        assert_eq!(retry_interval(base, 0), base);
        assert_eq!(retry_interval(base, 1), Duration::from_secs(2));
        assert_eq!(retry_interval(base, 3), Duration::from_secs(8));
        assert_eq!(retry_interval(base, 10), MAX_RETRY_INTERVAL);
        assert_eq!(retry_interval(base, u32::MAX), MAX_RETRY_INTERVAL);
        assert_eq!(
            retry_interval(Duration::from_secs(90), 0),
            Duration::from_secs(90)
        );
    }
}
