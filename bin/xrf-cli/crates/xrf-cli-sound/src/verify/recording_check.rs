use std::ops::RangeInclusive;

use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_report::Finding;
use xrf_sound::SoundHeader;
use xrf_sound_definition::SoundPaths;
use xrf_vfs::XrayAsset;

use crate::verify::sound_check_rule::SoundCheckRule;
use crate::verify::sound_tree::SoundTree;

/// Check of the sound files themselves.
pub(crate) struct RecordingCheck<'a> {
  pub(crate) tree: &'a SoundTree,
}

impl RecordingCheck<'_> {
  /// Channels that the game plays.
  const CHANNELS: RangeInclusive<u16> = 1..=2;

  /// Checks every sound file of the tree, in the order of their paths.
  pub(crate) fn check(&self) -> Vec<Finding> {
    let found: Vec<Vec<Finding>> = self.tree.recordings.par_iter().map(|it| self.check_file(it)).collect();

    found.into_iter().flatten().collect()
  }

  fn check_file(&self, asset: &XrayAsset) -> Vec<Finding> {
    let path: &str = asset.get_logical_path().as_str();
    let unreadable: Option<Finding> = self
      .decode(asset)
      .err()
      .map(|error| SoundCheckRule::UnreadableFile.report(error.to_string()));
    let duplicate: Option<Finding> = self.find_rival(asset).map(|rival| {
      SoundCheckRule::DuplicateFile.report(format!(
        "{rival} plays in its place where a sound is named without its extension"
      ))
    });

    unreadable
      .into_iter()
      .chain(duplicate)
      .map(|it| it.with_subject(Some(self.tree.format_place(path))))
      .collect()
  }

  /// Decodes the whole sound, and checks that the game can play it.
  fn decode(&self, asset: &XrayAsset) -> XrfResult {
    let header: SoundHeader = SoundHeader::read_strictly_from_bytes(&self.tree.search.read_asset(asset)?)?;

    if !Self::CHANNELS.contains(&header.channels) {
      return Err(XrfError::invalid(format!(
        "Sound has {} channels, not one or two",
        header.channels
      )));
    }

    if header.samples_count == 0 {
      return Err(XrfError::invalid("Sound has no samples"));
    }

    Ok(())
  }

  /// Finds the file of the same tree that plays when the sound of `asset` is named without the extension.
  fn find_rival(&self, asset: &XrayAsset) -> Option<String> {
    let name: &str = SoundPaths::find_name(asset.get_logical_path())?;
    let playing: XrayAsset = SoundPaths::new(name).ok()?.find(&self.tree.search)?;
    let path: &str = playing.get_logical_path().as_str();

    (path != asset.get_logical_path().as_str()).then(|| self.tree.format_place(path))
  }
}
