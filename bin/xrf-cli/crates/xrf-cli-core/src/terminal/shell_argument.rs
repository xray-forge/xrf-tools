use std::borrow::Cow;

/// Quotes an argument of a command line printed for a person to paste into a shell.
pub struct ShellArgument;

impl ShellArgument {
  /// Quotes `text` as one argument of the platform's shell, or returns it unchanged when every character is plain.
  ///
  /// POSIX shells get single quotes, which keep every character literal. Windows gets double quotes, which `cmd` and
  /// PowerShell read as one argument; PowerShell still interprets a `$` or backtick inside.
  pub fn quote(text: &str) -> Cow<'_, str> {
    if !text.is_empty() && text.chars().all(Self::is_plain) {
      return Cow::Borrowed(text);
    }

    if cfg!(windows) {
      Cow::Owned(format!("\"{}\"", text.replace('"', "\"\"")))
    } else {
      Cow::Owned(format!("'{}'", text.replace('\'', r"'\''")))
    }
  }

  /// Returns whether `character` is literal to the shell outside quotes.
  fn is_plain(character: char) -> bool {
    character.is_alphanumeric()
      || matches!(character, '-' | '_' | '.' | '/' | ':' | '+' | ',')
      || (cfg!(windows) && character == '\\')
  }
}

#[cfg(test)]
mod tests {
  use super::ShellArgument;

  #[test]
  fn leaves_a_plain_path_unquoted() {
    assert_eq!(ShellArgument::quote("gamedata/configs"), "gamedata/configs");
  }

  #[test]
  fn quotes_a_path_holding_a_space_or_a_special_character() {
    for path in [
      "game data/configs",
      "gamedata&configs",
      "gamedata;configs",
      "mods(1)",
      "",
    ] {
      let quoted: String = ShellArgument::quote(path).into_owned();

      if cfg!(windows) {
        assert_eq!(quoted, format!("\"{path}\""));
      } else {
        assert_eq!(quoted, format!("'{path}'"));
      }
    }
  }

  #[test]
  #[cfg(not(windows))]
  fn escapes_a_single_quote_inside_posix_quotes() {
    assert_eq!(ShellArgument::quote("it's"), r"'it'\''s'");
  }
}
