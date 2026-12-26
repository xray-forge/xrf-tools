use std::num::NonZeroUsize;
use std::str::FromStr;

use xrf_error::{XrfError, XrfResult};

use crate::execution::{ExecutionOrigin, ExecutionPlan, HostProcessors};

/// Worker limit a caller asked for, parsed and printed without looking at the machine.
///
/// [`Self::resolve`] turns it into an [`ExecutionPlan`] for this host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExecutionRequest {
  /// Every processor this process may use.
  Auto,
  /// Exactly this many workers.
  Workers(NonZeroUsize),
  /// Percentage of what the host offers.
  Share(NonZeroUsize),
}

impl ExecutionRequest {
  /// Largest worker count a command line may name, so a typo such as `--jobs 100000` is a usage error.
  ///
  /// It is fixed, not derived from the host, so one command line is valid on every machine. [`Self::Auto`] and
  /// [`Self::Share`] ignore it, as neither can exceed the machine.
  pub const MAX_WORKERS: usize = 1024;

  /// Resolves the request to a worker count on this host.
  pub fn resolve(&self) -> ExecutionPlan {
    match self {
      Self::Auto => ExecutionPlan::new(Self::available_parallelism(), ExecutionOrigin::Auto),
      Self::Workers(workers) => ExecutionPlan::new(*workers, ExecutionOrigin::Requested),
      Self::Share(percent) => ExecutionPlan::new(Self::share_of_host(*percent), ExecutionOrigin::Requested),
    }
  }

  /// Returns the number of processors this process may run on ([`HostProcessors`]), or one when unknown.
  ///
  /// Rayon's default ignores a process's affinity on Windows.
  fn available_parallelism() -> NonZeroUsize {
    HostProcessors::count()
  }

  /// Returns a percentage of the host's processors, rounded down, but at least one and at most the whole host.
  ///
  /// The upper limit matters because the variant can be built directly with more than 100%, which parsing rejects.
  fn share_of_host(percent: NonZeroUsize) -> NonZeroUsize {
    let host: NonZeroUsize = Self::available_parallelism();
    let workers: usize = (host.get().saturating_mul(percent.get()) / 100).min(host.get());

    NonZeroUsize::new(workers).unwrap_or(NonZeroUsize::MIN)
  }

  fn parse_workers(text: &str) -> XrfResult<Self> {
    match text.parse::<usize>() {
      Ok(0) => Err(XrfError::invalid("worker count must be at least 1")),
      Ok(workers) if workers > Self::MAX_WORKERS => Err(XrfError::invalid(format!(
        "worker count must be at most {}, got {workers}",
        Self::MAX_WORKERS
      ))),
      Ok(workers) => Ok(Self::Workers(
        NonZeroUsize::new(workers).expect("zero is rejected above"),
      )),
      Err(_) => Err(Self::unreadable(text)),
    }
  }

  fn parse_share(text: &str) -> XrfResult<Self> {
    match text.parse::<usize>() {
      Ok(0) => Err(XrfError::invalid("share must be at least 1%")),
      Ok(percent) if percent > 100 => Err(XrfError::invalid(format!("share must be at most 100%, got {percent}%"))),
      Ok(percent) => Ok(Self::Share(NonZeroUsize::new(percent).expect("zero is rejected above"))),
      Err(_) => Err(Self::unreadable(text)),
    }
  }

  fn unreadable(text: &str) -> XrfError {
    XrfError::invalid(format!(
      "expected `auto`, a worker count such as `4`, or a share such as `50%`, got `{text}`"
    ))
  }
}

impl FromStr for ExecutionRequest {
  type Err = XrfError;

  /// Parses `auto` in any case, a worker count, or a percentage. A sequential run is `1`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the accepted forms or the broken limit, with the text given.
  fn from_str(text: &str) -> XrfResult<Self> {
    let text: &str = text.trim();

    if text.eq_ignore_ascii_case("auto") {
      return Ok(Self::Auto);
    }

    match text.strip_suffix('%') {
      Some(percent) => Self::parse_share(percent.trim_end()),
      None => Self::parse_workers(text),
    }
  }
}
