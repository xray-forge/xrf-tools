use xrf_collections::BTreeMap;
use xrf_definition::{
  DefinitionEntry, DefinitionEntryField, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionSyntax,
};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::LtxValue;
use xrf_text::Wildcard;
use xrf_vfs::XrayLogicalPath;

use crate::rule::sound_directory::SoundDirectory;
use crate::rule::sound_mask::SoundMask;
use crate::rule::sound_rule_scope::SoundRuleScope;
use crate::settings::sound_settings::SoundSettings;
use crate::settings::sound_settings_override::SoundSettingsOverride;
use crate::sound::sound_definition::SoundDefinition;
use crate::sound::sound_layer::SoundLayer;
use crate::sound_paths::SoundPaths;

/// Reader of the fields of one definition, already checked against its schema.
pub(crate) struct SoundDefinitionFields<'a> {
  pub(crate) entry: &'a DefinitionEntry,
}

impl SoundDefinitionFields<'_> {
  /// Returns the preset and the settings that the definition sets.
  pub(crate) fn read_settings(&self) -> SoundSettingsOverride {
    self.read_settings_at("")
  }

  /// Returns the preset and the settings set under `prefix`, the path of a part with its dot, or nothing for the
  /// definition itself.
  fn read_settings_at(&self, prefix: &str) -> SoundSettingsOverride {
    let find_number = |name: &str| self.find_number(&format!("{prefix}{name}"));

    SoundSettingsOverride {
      preset: self.find_text(&format!("{prefix}preset")).map(String::from),
      min_distance: find_number("min_distance"),
      max_distance: find_number("max_distance"),
      volume: find_number("volume"),
      noise_distance: find_number("noise_distance"),
      is_occluded: self
        .find_text(&format!("{prefix}is_occluded"))
        .map(|text| text == "true"),
    }
  }

  /// Returns the settings of the preset `key`. Distances that cut it off are added to `issues` as a warning.
  pub(crate) fn read_preset(&self, key: &DefinitionKey, issues: &mut DefinitionIssues) -> SoundSettings {
    let settings: SoundSettings = self.read_settings().apply_to(&SoundSettings::default());

    if let Some(issue) = self.find_cut_off(key, "", &settings) {
      issues.push(issue);
    }

    settings
  }

  /// Returns the sound `key`, whose preset is one of `presets`. One with neither `files` nor `layers`, and each path
  /// that no recording can have, is added to `issues`. A layer whose distances cut it off is added as a warning.
  pub(crate) fn read_sound(
    &self,
    key: &DefinitionKey,
    presets: &BTreeMap<String, SoundSettings>,
    issues: &mut DefinitionIssues,
  ) -> Option<SoundDefinition> {
    let own: SoundSettingsOverride = self.read_settings();
    let preset: SoundSettings = own
      .preset
      .as_ref()
      .and_then(|name| presets.get(name))
      .copied()
      .unwrap_or_default();
    let settings: SoundSettings = own.apply_to(&preset);

    if !["files", "layers"].iter().any(|path| self.entry.holds(path)) {
      issues.push(DefinitionIssue::of_definition(
        ["files", "layers"]
          .iter()
          .find_map(|path| self.entry.find_unset(path))
          .unwrap_or(self.entry.get_location()),
        key,
        "has no recording: write its 'files' or its 'layers'",
      ));

      return None;
    }

    let layers: Vec<SoundLayer> = std::iter::once(None)
      .chain(self.entry.list_names("layers").into_iter().map(Some))
      .filter_map(|name| {
        let prefix: String = name.map_or_else(String::new, |name| format!("layers.{name}."));
        let files: Vec<String> = self.read_paths(&format!("{prefix}files"), key, issues, Self::normalize_recording)?;
        let settings: SoundSettings = self.read_settings_at(&prefix).apply_to(&settings);

        // Layers that take both distances from the sound share its issue.
        if let Some(issue) = self.find_cut_off(key, &prefix, &settings)
          && !issues.iter().any(|told| *told == issue)
        {
          issues.push(issue);
        }

        Some(SoundLayer::new(name.map(String::from), files, &settings))
      })
      .collect();

    Some(SoundDefinition {
      layers,
      noise_distance: settings.noise_distance,
      pitch_variation: self.find_number("pitch_variation").unwrap_or_default(),
      volume_variation: self.find_number("volume_variation").unwrap_or_default(),
    })
  }

  /// Returns the sounds that the rule `key` is for. A rule that has both of `directory` and `files` or neither, and each
  /// path that no sound can have, is added to `issues` and gives `None`.
  pub(crate) fn read_scope(&self, key: &DefinitionKey, issues: &mut DefinitionIssues) -> Option<SoundRuleScope> {
    match (self.entry.get_field("directory"), self.entry.get_field("files")) {
      (Some(directory), None) => match Self::read_directory(directory) {
        Ok(path) => return Some(SoundRuleScope::Directory(path)),
        Err(error) => issues.push(Self::refuse(directory, key, "directory", error)),
      },
      (None, Some(_)) => {
        return self
          .read_paths("files", key, issues, SoundMask::new)
          .map(SoundRuleScope::Files);
      }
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

  /// Returns the path of one recording in the form that a tree lists it in.
  fn normalize_recording(path: &str) -> XrfResult<String> {
    if path.contains([Wildcard::ANY, Wildcard::ONE]) {
      return Err(XrfError::invalid(format!(
        "the path '{path}' has a * or a ?, but a sound lists each of its recordings"
      )));
    }

    if !SoundPaths::is_file(path) {
      return Err(XrfError::invalid(format!(
        "'{path}' is no full path of a recording, such as sounds\\weapons\\shot.ogg"
      )));
    }

    XrayLogicalPath::normalize(path)
  }

  /// Returns the paths that the field at `path` of the definition `key` lists, each made by `create`; `None` when one
  /// of them is refused, now or by the schema.
  fn read_paths<T>(
    &self,
    path: &str,
    key: &DefinitionKey,
    issues: &mut DefinitionIssues,
    create: impl Fn(&str) -> XrfResult<T>,
  ) -> Option<Vec<T>> {
    let field: &DefinitionEntryField = self.entry.get_field(path)?;

    if issues.has_failure(key, path) {
      return None;
    }

    let mut refuse = |error: XrfError| issues.push(Self::refuse(field, key, path, error));
    let texts: Vec<String> = DefinitionSyntax::split_texts(&field.value)
      .map_err(|message| refuse(XrfError::invalid(message)))
      .ok()?;
    let mut paths: Vec<T> = Vec::with_capacity(texts.len());

    for text in &texts {
      match LtxValue::unquote_text(text)
        .map_err(XrfError::invalid)
        .and_then(&create)
      {
        Ok(path) => paths.push(path),
        Err(error) => refuse(error),
      }
    }

    (paths.len() == texts.len()).then_some(paths)
  }

  /// Returns a warning where `settings`, those of the part under `prefix` of the definition `key`, silence a sound
  /// before the distance up to which it plays at full volume. It is at the distance that the part sets, else at the
  /// definition's own. One that takes both from its preset has none, as the preset has its own.
  fn find_cut_off(&self, key: &DefinitionKey, prefix: &str, settings: &SoundSettings) -> Option<DefinitionIssue> {
    let SoundSettings {
      min_distance,
      max_distance,
      ..
    } = settings;

    if min_distance <= max_distance {
      return None;
    }

    [prefix, ""]
      .iter()
      .flat_map(|prefix| ["max_distance", "min_distance"].map(|name| format!("{prefix}{name}")))
      .find_map(|path| Some((self.entry.get_field(&path)?, path)))
      .map(|(field, path)| {
        DefinitionIssue::of_field(
          &field.location,
          key,
          &path,
          format!("silences it from {max_distance} m, and it plays at full volume up to {min_distance} m"),
        )
        .into_warning()
      })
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
