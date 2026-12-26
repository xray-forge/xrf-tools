use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_renderer_core::ShaderLines;

/// Composes a WGSL module with its imports inlined.
pub(crate) struct ShaderComposer;

impl ShaderComposer {
  /// Inlines `#import "module"` lines, each module once, and gathers WGSL's `enable` lines at the top, since they must
  /// come before any declaration.
  ///
  /// A directive stands alone on its line. Every other line passes through unchanged, and each run of a module's lines
  /// follows a marker naming its source (`ShaderLines`).
  ///
  /// # Errors
  ///
  /// Returns an error for a module `read` cannot provide, or for an unknown directive.
  pub(crate) fn compose<'a>(entry: &str, read: &dyn Fn(&str) -> XrfResult<&'a str>) -> XrfResult<String> {
    let mut output: String = String::new();
    let mut imported: BTreeSet<String> = BTreeSet::new();
    let mut enables: BTreeSet<String> = BTreeSet::new();

    Self::append_module(entry, read, &mut imported, &mut enables, &mut output)?;

    Ok(enables.into_iter().map(|line| line + "\n").collect::<String>() + &output)
  }

  /// Returns the modules `entry` is composed from, itself included.
  ///
  /// # Errors
  ///
  /// Returns an error for a module `read` cannot provide, or for an unknown directive.
  pub(crate) fn list_modules<'a>(
    entry: &str,
    read: &dyn Fn(&str) -> XrfResult<&'a str>,
  ) -> XrfResult<BTreeSet<String>> {
    let mut imported: BTreeSet<String> = BTreeSet::new();
    let mut enables: BTreeSet<String> = BTreeSet::new();
    let mut output: String = String::new();

    Self::append_module(entry, read, &mut imported, &mut enables, &mut output)?;

    Ok(imported)
  }

  fn append_module<'a>(
    name: &str,
    read: &dyn Fn(&str) -> XrfResult<&'a str>,
    imported: &mut BTreeSet<String>,
    enables: &mut BTreeSet<String>,
    output: &mut String,
  ) -> XrfResult {
    if !imported.insert(name.to_string()) {
      return Ok(());
    }

    // A directive ends a run of lines, so the next line needs a marker again.
    let mut is_run_started: bool = false;

    for (index, line) in read(name)?.lines().enumerate() {
      let directive: &str = line.trim();

      if let Some(rest) = directive.strip_prefix("#import ") {
        is_run_started = false;
        Self::append_module(rest.trim().trim_matches('"'), read, imported, enables, output)?;
      } else if directive.starts_with('#') {
        return Err(XrfError::invalid(format!(
          "Unknown directive '{directive}' at '{name}' line {}",
          index + 1
        )));
      } else if directive.starts_with("enable ") {
        is_run_started = false;
        enables.insert(directive.to_string());
      } else {
        if !is_run_started {
          is_run_started = true;
          output.push_str(&ShaderLines::mark(name, index + 1));
          output.push('\n');
        }

        output.push_str(line);
        output.push('\n');
      }
    }

    Ok(())
  }
}
