use log::Level;

/// The first line of a record as `LogLayout` writes it, read back: `[<time> <level> <target>] <text>`, the level padded
/// to five letters.
pub(crate) struct LogRecordHead<'a> {
  pub(crate) timestamp: &'a str,
  pub(crate) level: Level,
  pub(crate) target: &'a str,
  pub(crate) text: &'a str,
}

impl<'a> LogRecordHead<'a> {
  /// How wide the layout pads a level's name, the longest's width.
  const LEVEL_WIDTH: usize = 5;

  /// What ends the bracketed part of a head.
  const HEAD_END: &'static str = "] ";

  /// The head `line` is, none where it is no record's first line. A further line is written indented, so a line that
  /// starts with the bracket is a head wherever its time and level read; its target runs to the first `] ` after them,
  /// spaces and all, as `log` takes any text for a target.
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
