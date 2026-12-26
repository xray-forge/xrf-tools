use std::ops::Range;

use log::Level;

/// Positions of the parts of a record's first line, `[<time> <level> <target>] <text>` with the level padded to five.
#[derive(Clone, Debug)]
pub(crate) struct LogRecordHead {
  pub(crate) timestamp: Range<usize>,
  pub(crate) level: Level,
  pub(crate) target: Range<usize>,
  /// Start of the text, which runs to the end of the line.
  pub(crate) text: usize,
}

impl LogRecordHead {
  /// Padded level width.
  const LEVEL_WIDTH: usize = 5;

  /// End of the bracketed head.
  const HEAD_END: &'static str = "] ";

  /// Parses `line` as a record head, or returns `None` for a continuation line, which is indented.
  ///
  /// The target runs to the first `] ` after the level and can hold spaces.
  pub(crate) fn parse(line: &str) -> Option<Self> {
    let (timestamp, rest) = line.strip_prefix('[')?.split_once(' ')?;

    if !timestamp.starts_with(|first: char| first.is_ascii_digit()) {
      return None;
    }

    let level: Level = rest.get(..Self::LEVEL_WIDTH)?.trim_end().parse().ok()?;
    let rest: &str = rest.get(Self::LEVEL_WIDTH..)?.strip_prefix(' ')?;
    let (target, text) = rest
      .split_once(Self::HEAD_END)
      .or_else(|| rest.strip_suffix(']').map(|target| (target, "")))?;
    let target_start: usize = line.len() - rest.len();

    Some(Self {
      timestamp: 1..1 + timestamp.len(),
      level,
      target: target_start..target_start + target.len(),
      text: line.len() - text.len(),
    })
  }
}
