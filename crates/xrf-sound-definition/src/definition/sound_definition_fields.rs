use xrf_definition::{
  DefinitionEntry, DefinitionEntryField, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionSyntax,
};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::LtxValue;

use crate::rule::sound_directory::SoundDirectory;
use crate::rule::sound_mask::SoundMask;
use crate::rule::sound_rule_scope::SoundRuleScope;
use crate::settings::sound_settings_override::SoundSettingsOverride;

/// Reader of the fields of one definition, already checked against its schema.
pub(crate) struct SoundDefinitionFields<'a> {
  pub(crate) entry: &'a DefinitionEntry,
}

impl SoundDefinitionFields<'_> {
  /// Returns the preset and the settings that the definition sets.
  pub(crate) fn read_settings(&self) -> SoundSettingsOverride {
    SoundSettingsOverride {
      preset: self.find_text("preset").map(String::from),
      min_distance: self.find_number("min_distance"),
      max_distance: self.find_number("max_distance"),
      volume: self.find_number("volume"),
      noise_distance: self.find_number("noise_distance"),
      is_occluded: self.find_text("is_occluded").map(|text| text == "true"),
    }
  }

  /// Returns the sounds that the rule `key` is for. A rule that has both of `directory` and `files` or neither, and each
  /// path that no sound can have, is added to `issues` and gives `None`.
  pub(crate) fn read_scope(&self, key: &DefinitionKey, issues: &mut DefinitionIssues) -> Option<SoundRuleScope> {
    match (self.entry.get_field("directory"), self.entry.get_field("files")) {
      (Some(directory), None) => match Self::read_directory(directory) {
        Ok(path) => return Some(SoundRuleScope::Directory(path)),
        Err(error) => issues.push(Self::refuse(directory, key, "directory", error)),
      },
      (None, Some(files)) => return Self::read_files(files, key, issues).map(SoundRuleScope::Files),
      (Some(directory), Some(files)) => issues.push(self.refuse_both(directory, files, key)),
      (None, None) => issues.push(DefinitionIssue::of_definition(
        ["directory", "files"]
          .iter()
          .find_map(|path| self.entry.find_unset(path))
          .unwrap_or(self.entry.get_location()),
        key,
        "is for no sound: write its 'directory' or its 'files'",
      )),
    }

    None
  }

  fn read_directory(field: &DefinitionEntryField) -> XrfResult<SoundDirectory> {
    SoundDirectory::new(LtxValue::unquote_text(&field.value.to_string()).map_err(XrfError::invalid)?)
  }

  /// Returns the masks of the field `files` of the rule `key`, `None` when one of them is refused.
  fn read_files(
    field: &DefinitionEntryField,
    key: &DefinitionKey,
    issues: &mut DefinitionIssues,
  ) -> Option<Vec<SoundMask>> {
    let mut refuse = |error: XrfError| issues.push(Self::refuse(field, key, "files", error));
    let texts: Vec<String> = DefinitionSyntax::split_texts(&field.value)
      .map_err(|message| refuse(XrfError::invalid(message)))
      .ok()?;
    let mut masks: Vec<SoundMask> = Vec::with_capacity(texts.len());

    for text in &texts {
      match LtxValue::unquote_text(text)
        .map_err(XrfError::invalid)
        .and_then(SoundMask::new)
      {
        Ok(mask) => masks.push(mask),
        Err(error) => refuse(error),
      }
    }

    (masks.len() == texts.len()).then_some(masks)
  }

  /// Creates the issue of the rule `key` that has both fields, at the one added to the other: by a patch in another file
  /// than the rule's, else on the later line.
  fn refuse_both(
    &self,
    directory: &DefinitionEntryField,
    files: &DefinitionEntryField,
    key: &DefinitionKey,
  ) -> DefinitionIssue {
    let order = |field: &DefinitionEntryField| {
      (
        field.location.file != self.entry.get_location().file,
        field.location.line,
      )
    };
    let (added, path, other): (&DefinitionEntryField, &str, &str) = if order(directory) > order(files) {
      (directory, "directory", "files")
    } else {
      (files, "files", "directory")
    };

    DefinitionIssue::of_field(
      &added.location,
      key,
      path,
      format!("stands beside '{other}': a rule has one of the two"),
    )
  }

  /// Creates the issue of the `field` at `path` that has a path refused with `error`.
  fn refuse(field: &DefinitionEntryField, key: &DefinitionKey, path: &str, error: XrfError) -> DefinitionIssue {
    // The issue has a severity of its own, so the kind of the error says nothing more.
    let message: String = match error {
      XrfError::Invalid { message } => message,
      error => error.to_string(),
    };

    DefinitionIssue::of_field(&field.location, key, path, message)
  }

  fn find_text(&self, path: &str) -> Option<&str> {
    match &self.entry.get_field(path)?.value {
      LtxValue::Text(text) => Some(text),
      LtxValue::List(_) | LtxValue::Record(_) => None,
    }
  }

  fn find_number(&self, path: &str) -> Option<f32> {
    self.find_text(path)?.parse().ok()
  }
}
