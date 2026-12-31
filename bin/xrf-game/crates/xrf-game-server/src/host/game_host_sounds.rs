use xrf_definition::DefinitionIssues;
use xrf_error::{XrfError, XrfResult};
use xrf_game_sound::SoundRangeSource;
use xrf_sound_definition::SoundSettings;
use xrf_sound_xray_import::XraySoundImport;
use xrf_vfs::XraySearch;

use crate::host::game_host::GameHost;

impl SoundRangeSource for GameHost {
  /// Finds the settings of `sounds\<reference>.ogg` in the tree's definitions. The sound itself is read only in a tree
  /// that has none, and only its start, which holds X-Ray's comment.
  fn read_range(&self, reference: &str) -> XrfResult<f32> {
    let reference: &str = reference.trim();
    let path: String = format!("sounds\\{reference}.ogg");
    let search: XraySearch = self.get_file_system().search()?;

    // A rule gives settings to any path, so a sound that nobody has would be heard without this.
    if search.find(&path)?.is_none() {
      return Err(XrfError::not_found(format!("the tree holds no {path}")));
    }

    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let settings: XrfResult<SoundSettings> =
      self
        .get_sound_definitions()
        .resolve(&search, reference, &mut issues, || {
          XraySoundImport::read_ogg_head(&search.read_head(&path, XraySoundImport::OGG_HEAD_SIZE)?)
        });

    for issue in &issues {
      log::warn!("Definitions of sounds: {issue}");
    }

    Ok(settings?.noise_distance)
  }
}
