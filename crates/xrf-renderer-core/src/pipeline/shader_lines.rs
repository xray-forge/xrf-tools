/// Maps lines of a composed shader back to their modules.
///
/// Each run of one module's lines starts with a marker comment naming the module and the run's first line in it.
pub struct ShaderLines;

impl ShaderLines {
  /// Start of a marker, followed by the module's name, a colon and the run's first line.
  pub const MARKER: &'static str = "// module: ";
  /// Prefix of a composed line and column in a compiler's error.
  const ERROR_PLACE: &'static str = "wgsl:";

  /// Returns the marker starting a run of `module` at its one-based `line`.
  pub fn mark(module: &str, line: usize) -> String {
    format!("{}{module}:{line}", Self::MARKER)
  }

  /// Writes a composed `line` and `column` as a compiler's error does, for `annotate` to find.
  pub fn name_place(line: u32, column: u32) -> String {
    format!("{}{line}:{column}", Self::ERROR_PLACE)
  }

  /// Returns the module and one-based line behind the composed `line`, or `None` when no marker precedes it.
  pub fn locate(code: &str, line: usize) -> Option<(&str, usize)> {
    let lines: Vec<&str> = code.lines().take(line.saturating_sub(1)).collect();

    lines.iter().enumerate().rev().find_map(|(index, text)| {
      let (module, first) = text.strip_prefix(Self::MARKER)?.rsplit_once(':')?;

      Some((module, first.parse::<usize>().ok()? + (line - 2 - index)))
    })
  }

  /// Returns `error` with the module and line added after each composed place it names (`wgsl:LINE:COLUMN`).
  pub fn annotate(code: &str, error: &str) -> String {
    let mut annotated: String = String::with_capacity(error.len());
    let mut rest: &str = error;

    while let Some(at) = rest.find(Self::ERROR_PLACE) {
      let (before, after) = rest.split_at(at + Self::ERROR_PLACE.len());
      let line_digits: usize = after.bytes().take_while(u8::is_ascii_digit).count();
      let column_digits: usize = after[line_digits..]
        .strip_prefix(':')
        .map_or(0, |column| column.bytes().take_while(u8::is_ascii_digit).count() + 1);
      let end: usize = line_digits + column_digits;

      annotated.push_str(before);
      annotated.push_str(&after[..end]);

      if let Some((module, module_line)) = after[..line_digits]
        .parse::<usize>()
        .ok()
        .and_then(|line| Self::locate(code, line))
      {
        annotated.push_str(&format!(" ({module}:{module_line})"));
      }

      rest = &after[end..];
    }

    annotated.push_str(rest);
    annotated
  }
}
