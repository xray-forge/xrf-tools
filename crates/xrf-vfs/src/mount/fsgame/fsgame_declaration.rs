use xrf_error::{XrfError, XrfResult};

/// Declaration line of `fsgame.ltx`: an alias and the path it stands for.
///
/// Despite the extension, the file has no LTX sections. Each value has three required and three optional fields:
/// `recurs | notif | root | add | ext | description`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsgameDeclaration {
  /// Alias including its dollar signs, such as `$game_data$`.
  pub alias: String,
  /// Whether the engine scans the path recursively.
  pub is_recursive: bool,
  /// Whether change notifications are enabled for the path; stored but not acted on.
  pub is_notified: bool,
  /// Alias or path that supplies the base directory.
  pub root_alias: String,
  /// Directory appended to the root, absent when the alias names the root itself.
  pub addition: Option<String>,
  /// Raw file filter, such as `*.ogf;*.omf`.
  pub extensions: Option<String>,
  /// Human-readable description.
  pub description: Option<String>,
}

impl FsgameDeclaration {
  /// Parses one declaration line, ignoring whitespace around the alias and fields.
  ///
  /// # Errors
  ///
  /// Returns an error when the line has no `=` or fewer than the three required fields.
  pub fn parse(line: &str) -> XrfResult<Self> {
    let Some((alias, value)) = line.split_once('=') else {
      return Err(XrfError::invalid(format!("fsgame declaration has no '=': {line}")));
    };

    let alias: &str = alias.trim();
    let fields: Vec<&str> = value.split('|').map(str::trim).collect();

    if fields.len() < 3 {
      return Err(XrfError::invalid(format!(
        "fsgame declaration '{alias}' has {} field(s), expected at least 3",
        fields.len()
      )));
    }

    Ok(Self {
      addition: Self::optional(fields.get(3)),
      alias: alias.to_string(),
      description: Self::optional(fields.get(5)),
      extensions: Self::optional(fields.get(4)),
      is_notified: Self::flag(fields[1]),
      is_recursive: Self::flag(fields[0]),
      root_alias: fields[2].to_string(),
    })
  }

  /// Returns whether a line is a declaration: anything but a blank line or a `;` comment. [`Self::parse`] can still
  /// refuse it.
  pub fn is_declaration(line: &str) -> bool {
    let line: &str = line.trim();

    !line.is_empty() && !line.starts_with(';')
  }

  /// Returns the addition without trailing separators, or `None` when it is empty.
  pub fn get_addition_segment(&self) -> Option<&str> {
    self
      .addition
      .as_deref()
      .map(|addition| addition.trim_end_matches(['\\', '/']))
      .filter(|addition| !addition.is_empty())
  }

  /// Returns whether a flag is set, as `CInifile::isBool` reads it: exactly `on`, `yes`, `true` or `1`,
  /// case-sensitively.
  fn flag(field: &str) -> bool {
    matches!(field, "on" | "yes" | "true" | "1")
  }

  fn optional(field: Option<&&str>) -> Option<String> {
    field
      .map(|field| field.trim())
      .filter(|field| !field.is_empty())
      .map(ToString::to_string)
  }
}
