use xrf_definition::DefinitionIssues;
use xrf_error::{XrfError, XrfResult};
use xrf_game_sound::SoundRangeSource;
use xrf_sound_definition::{SoundPaths, SoundSettings};
use xrf_sound_xray_import::XraySoundImport;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::host::game_host::GameHost;

impl SoundRangeSource for GameHost {
  /// Finds the settings of the sound in the tree's definitions. The sound itself is read only in a tree without rules,
  /// and only the start of an Ogg, which holds X-Ray's comment.
  fn read_range(&self, reference: &str) -> XrfResult<f32> {
    let reference: &str = reference.trim();
    let search: XraySearch = self.get_file_system().search()?;

    // A rule gives settings to any name, so a sound that the tree lacks would be heard without this.
    let asset: XrayAsset = SoundPaths::new(reference)?
      .find(&search)
      .ok_or_else(|| XrfError::not_found("the tree holds no such file"))?;
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let settings: XrfResult<SoundSettings> =
      self
        .get_sound_definitions()
        .resolve(&search, reference, &mut issues, || {
          XraySoundImport::read_settings(&search, &asset)
        });

    for issue in &issues {
      log::warn!("Definitions of sounds: {issue}");
    }

    Ok(settings?.noise_distance)
  }
}
