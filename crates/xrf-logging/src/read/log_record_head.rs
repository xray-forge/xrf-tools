use log::Level;

/// The first line of a record as `LogLayout` writes it, read back: `[<time> <level> <target>] <text>`.
pub(crate) struct LogRecordHead<'a> {
  pub(crate) timestamp: &'a str,
  pub(crate) level: Level,
  pub(crate) target: &'a str,
  pub(crate) text: &'a str,
}

impl<'a> LogRecordHead<'a> {
  /// The head `line` is, none where it is no record's first line: a further line, indented, or anything else.
  pub(crate) fn parse(line: &'a str) -> Option<Self> {
    let (header, text) = line.strip_prefix('[')?.split_once(']')?;
    let mut words = header.split_whitespace();
    let timestamp: &str = words
      .next()
      .filter(|timestamp| timestamp.starts_with(|first: char| first.is_ascii_digit()))?;
    let level: Level = words.next()?.parse().ok()?;
    let target: &str = words.next().unwrap_or_default();

    if words.next().is_some() {
      return None;
    }

    Some(Self {
      timestamp,
      level,
      target,
      text: text.strip_prefix(' ').unwrap_or(text),
    })
  }
}
