use xrf_definition::DefinitionIssues;
use xrf_error::{XrfError, XrfResult};
use xrf_game_sound::SoundRangeSource;
use xrf_sound_definition::{SoundDefinition, SoundPaths, SoundSettings};
use xrf_sound_xray_import::XraySoundImport;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::host::game_host::GameHost;

impl SoundRangeSource for GameHost {
  fn read_definition_range(&self, name: &str) -> XrfResult<f32> {
    let sound: &SoundDefinition = self
      .get_sound_definitions()
      .sounds
      .get(name)
      .ok_or_else(|| XrfError::not_found("no definition declares it"))?;
    let search: XraySearch = self.get_file_system().search()?;

    let mut is_present: bool = false;
    let mut missing: Vec<&str> = Vec::new();

    for file in sound.layers.iter().flat_map(|layer| &layer.files) {
      if SoundPaths::new(file)?.find(&search).is_some() {
        is_present = true;
      } else {
        missing.push(file);
      }
    }

    // The loop does not know which recording a play takes, so one of them is enough to be heard.
    if !is_present {
      return Err(XrfError::not_found(format!(
        "the tree holds none of its recordings: {}",
        missing.join(", ")
      )));
    }

    if !missing.is_empty() {
      log::warn!(
        "Sound '{name}' names what the tree does not hold: {}",
        missing.join(", ")
      );
    }

    Ok(sound.noise_distance)
  }

  /// Finds the settings of the sound in the tree's definitions. The sound itself is read only in a tree without rules,
  /// and only the start of an Ogg, which holds X-Ray's comment.
  fn read_path_range(&self, path: &str) -> XrfResult<f32> {
    let path: &str = path.trim();
    let search: XraySearch = self.get_file_system().search()?;

    // A rule gives settings to any name, so a sound that the tree lacks would be heard without this.
    let asset: XrayAsset = SoundPaths::new(path)?
      .find(&search)
      .ok_or_else(|| XrfError::not_found("the tree holds no such file"))?;
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let settings: XrfResult<SoundSettings> = self.get_sound_definitions().resolve(&search, path, &mut issues, || {
      XraySoundImport::read_settings(&search, &asset)
    });

    for issue in &issues {
      log::warn!("Definitions of sounds: {issue}");
    }

    Ok(settings?.noise_distance)
  }
}
