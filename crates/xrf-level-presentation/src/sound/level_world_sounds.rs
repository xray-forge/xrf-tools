use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_level_source::{LevelConfigs, SelectedLevel};
use xrf_ltx::LtxResolution;
use xrf_ltx_project::LtxProject;
use xrf_session::SessionSnapshot;
use xrf_vfs::{XrayLogicalPath, XraySearch};
use xrf_world::{WorldLevelSounds, WorldMusicTrack};

use crate::objects::LevelObjectsDescription;
use crate::sound::{LevelMusicParameters, LevelSoundEmitters, LevelSoundFiles, LevelSoundFilesPart};

/// Level sounds independent of weather (`CLevelSoundManager::Load`, `CCustomZone::Load`): emitters and the
/// `music_tracks` its `game.ltx` section names.
pub(crate) struct LevelWorldSounds;

impl LevelWorldSounds {
  const GAME: &'static str = "game.ltx";

  /// Reads the level's sounds; emitters are unnamed when the object listing is unreadable.
  ///
  /// # Errors
  ///
  /// Returns an error when the game's configs cannot be opened.
  pub(crate) fn read(level: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<WorldLevelSounds> {
    let objects: Option<LevelObjectsDescription> = LevelObjectsDescription::read(level, search).ok();

    LevelSoundFilesPart::with_files(level, search, |files| {
      let emitters: LevelSoundEmitters = LevelSoundEmitters::read(level, search, objects.as_ref(), files);

      Ok(WorldLevelSounds {
        engine: level.engine.engine,
        statics: emitters.statics,
        music: Self::read_music(level, search, files)?,
        zones: emitters.zones,
      })
    })
  }

  /// Reads the level's music tracks in config order; empty without `game.ltx` or a `music_tracks` section.
  fn read_music(
    level: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    files: &LevelSoundFiles<'_>,
  ) -> XrfResult<Vec<WorldMusicTrack>> {
    let name: String = level.source.get_name().unwrap_or_default();
    let project: LtxProject = LevelConfigs::of(level).open(search)?;
    let path: XrayLogicalPath = project.config_path(Self::GAME)?;

    if project.search().find(path.as_str())?.is_none() {
      return Ok(Vec::new());
    }

    let game: Arc<LtxResolution> = project.read_resolution(&path)?;
    let Some(section) = game
      .ltx
      .get_from(&name, "music_tracks")
      .map(str::trim)
      .filter(|section| !section.is_empty())
    else {
      return Ok(Vec::new());
    };

    Ok(
      game
        .ltx
        .section(section)
        .map(|tracks| {
          tracks
            .iter()
            .map(|(track, parameters)| Self::read_track(track, parameters, files))
            .collect()
        })
        .unwrap_or_default(),
    )
  }

  /// Reads a track as `SMusicTrack::Load` does. A pause with equal ends widens by one second.
  fn read_track(track: &str, parameters: &str, files: &LevelSoundFiles<'_>) -> WorldMusicTrack {
    let LevelMusicParameters {
      hours: [from_hour, to_hour],
      volume,
      mut pause,
    } = LevelMusicParameters::scan(parameters);

    if pause[0] == pause[1] {
      pause[1] += 1;
    }

    let stereo = files.get(track);
    let halves = (stereo.info.is_none()).then(|| [files.get(&format!("{track}_l")), files.get(&format!("{track}_r"))]);
    let to_millis = |value: i64, scale: i64| u32::try_from(value.saturating_mul(scale).max(0)).unwrap_or(u32::MAX);

    WorldMusicTrack {
      name: track.to_owned(),
      stereo,
      halves,
      hours: [to_millis(from_hour, 3_600_000), to_millis(to_hour, 3_600_000)],
      volume,
      pause: [to_millis(pause[0], 1000), to_millis(pause[1], 1000)],
    }
  }
}
