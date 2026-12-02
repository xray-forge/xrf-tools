use log::Level;

/// Parsed first line of a record as `LogLayout` writes it: `[<time> <level> <target>] <text>`, level padded to five.
pub(crate) struct LogRecordHead<'a> {
  pub(crate) timestamp: &'a str,
  pub(crate) level: Level,
  pub(crate) target: &'a str,
  pub(crate) text: &'a str,
}

impl<'a> LogRecordHead<'a> {
  /// Padded level width.
  const LEVEL_WIDTH: usize = 5;

  /// End of the bracketed head.
  const HEAD_END: &'static str = "] ";

  /// Parses `line` as a record head; `None` for continuation lines, which are indented. The target runs to the first `]
  /// ` after the level, spaces included.
  pub(crate) fn parse(line: &'a str) -> Option<Self> {
    let (timestamp, rest) = line.strip_prefix('[')?.split_once(' ')?;

    if !timestamp.starts_with(|first: char| first.is_ascii_digit()) {
      return None;
    }

    let level: Level = rest.get(..Self::LEVEL_WIDTH)?.trim_end().parse().ok()?;
    let rest: &str = rest.get(Self::LEVEL_WIDTH..)?.strip_prefix(' ')?;
    let (target, text) = rest
      .split_once(Self::HEAD_END)
      .or_else(|| rest.strip_suffix(']').map(|target| (target, "")))?;

    Some(Self {
      timestamp,
      level,
      target,
      text,
    })
  }
}
