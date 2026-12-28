use std::io::Result as IoResult;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use xrf_cache::{AppCache, AppCacheUsage};
use xrf_game_console::Pending;

/// What the caches hold on disk, measured again and again on another thread while the Cache panel is open.
#[derive(Debug, Default)]
pub(crate) struct GameCacheMeasurement {
  /// Measurement in progress.
  pending: Option<Pending<AppCacheUsage>>,
  /// Last measurement; `None` before the first.
  usage: Option<AppCacheUsage>,
  /// Time the next measurement starts; `None` starts one at once.
  next: Option<Instant>,
  /// Reason measuring failed, after which it is not tried again.
  failure: Option<String>,
}

impl GameCacheMeasurement {
  /// Gap between an answer and the next measurement.
  pub(crate) const PERIOD: Duration = Duration::from_secs(2);

  /// Name of the measuring thread.
  const THREAD: &'static str = "cache-usage";

  /// Failure when the measuring thread ended without an answer.
  const LOST: &'static str = "the measurement ended without an answer";

  /// Returns the last measurement, or `None` before the first.
  pub(crate) fn get_usage(&self) -> Option<&AppCacheUsage> {
    self.usage.as_ref()
  }

  /// Returns why measuring failed, if it did.
  pub(crate) fn get_failure(&self) -> Option<&str> {
    self.failure.as_deref()
  }

  /// Takes the answer of a measurement that ended and starts the next one of `cache` when due at `now`, never waiting.
  pub(crate) fn follow(&mut self, cache: &AppCache, now: Instant) {
    if let Some(answer) = self.pending.as_mut().and_then(|pending| pending.try_take(now)) {
      self.pending = None;
      self.next = Some(now + Self::PERIOD);

      match answer {
        Ok(usage) => self.usage = Some(usage),
        Err(reason) => self.failure = Some(reason),
      }
    }

    if self.pending.is_none() && self.failure.is_none() && self.next.is_none_or(|next| now >= next) {
      match Self::start(cache.clone()) {
        Ok(pending) => self.pending = Some(pending),
        Err(error) => self.failure = Some(error.to_string()),
      }
    }
  }

  /// Measures `cache` on a new thread.
  fn start(cache: AppCache) -> IoResult<Pending<AppCacheUsage>> {
    let (reply, answer) = mpsc::channel();

    thread::Builder::new().name(String::from(Self::THREAD)).spawn(move || {
      // The panel may already be shut, so a failed send is ignored.
      let _ = reply.send(cache.measure());
    })?;

    Ok(Pending::new(answer, |usage: AppCacheUsage| usage, Self::LOST))
  }
}
