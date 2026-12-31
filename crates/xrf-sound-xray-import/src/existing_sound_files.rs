use xrf_definition::{DefinitionIssue, DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_error::{XrfError, XrfResult};
use xrf_sound_definition::SoundDefinitions;

/// Definition files for sounds that a tree has before an import writes others.
#[derive(Clone, Debug, Default)]
pub struct ExistingSoundFiles {
  /// Those with a preset or a rule, which would count beside the new ones, so an import replaces them.
  replaced: Vec<DefinitionSource>,
  kept: Vec<DefinitionSource>,
}

impl ExistingSoundFiles {
  /// Sorts `files`, every definition file for sounds of the tree. One that does not parse is kept.
  pub fn new(files: Vec<DefinitionSource>) -> Self {
    let (replaced, kept): (Vec<DefinitionSource>, Vec<DefinitionSource>) =
      files.into_iter().partition(SoundDefinitions::has_settings);

    Self { replaced, kept }
  }

  /// Returns the paths of the files that an import replaces.
  pub fn list_replaced(&self) -> impl Iterator<Item = &str> {
    self.replaced.iter().map(|file| file.path.as_str())
  }

  /// Checks that the game takes the kept files together with `written`, the new ones. A new file takes the place of one
  /// at its path.
  ///
  /// # Errors
  ///
  /// Returns an error with every failure, as for a file that does not parse, a name that both define, or a preset of a
  /// replaced file.
  pub fn check_beside(&self, written: &[DefinitionSource]) -> XrfResult {
    let mut files: Vec<DefinitionSource> = self
      .kept
      .iter()
      .filter(|file| !written.iter().any(|it| it.path.eq_ignore_ascii_case(&file.path)))
      .cloned()
      .collect();

    if files.is_empty() {
      return Ok(());
    }

    files.extend_from_slice(written);

    let mut issues: DefinitionIssues = DefinitionIssues::default();

    SoundDefinitions::read(&[DefinitionLayer { files }], &mut issues);

    let failures: Vec<String> = issues.list_failures().map(DefinitionIssue::to_string).collect();

    if failures.is_empty() {
      Ok(())
    } else {
      Err(XrfError::invalid(format!(
        "The files for sounds that stay do not read beside the new ones:\n{}",
        failures.join("\n")
      )))
    }
  }
}
