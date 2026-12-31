use std::time::{Duration, Instant};

use xrf_error::XrfResult;

use crate::level::{LevelPart, PackedLevel};

/// Level part compiled beside an earlier part that had already made all its inputs. Only the compile runs early; the
/// part is still settled in its turn.
pub(crate) struct EarlyLevelPart {
  pub(crate) part: LevelPart,
  pub(crate) started: Instant,
  pub(crate) duration: Duration,
  pub(crate) packed: XrfResult<PackedLevel>,
}
