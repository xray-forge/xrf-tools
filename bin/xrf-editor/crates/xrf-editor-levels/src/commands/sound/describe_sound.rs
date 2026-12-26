use tauri::State;
use xrf_audio::{AudioSceneReport, AudioServer};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_render::WorldState;
use xrf_level_presentation::LevelSoundReport;
use xrf_renderer_contract::{RenderSceneId, RenderViewportId};
use xrf_world::{WorldSceneSound, WorldSoundReport};

/// Describes the sound of the level a viewport shows, or none when it shows no level.
///
/// It lists each sound with its position and heard loudness, the music, the ambient channels, and every sound that
/// could not play.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_sound")]
pub(crate) async fn levels_describe_sound(
  world: State<'_, WorldState>,
  audio: State<'_, AudioServer>,
  execution: State<'_, ExecutionState>,
  viewport: RenderViewportId,
) -> TauriResult<Option<WorldSoundReport>> {
  let Some(WorldSceneSound {
    scene: RenderSceneId(scene),
    report,
  }) = world.lock().report_sound(viewport)
  else {
    return Ok(None);
  };
  let audio: AudioServer = AudioServer::clone(&audio);
  let heard: Option<AudioSceneReport> = execution
    .run_blocking("Describing the level's sound", move || {
      audio.describe_scene(scene).map_err(|error| error.to_string())
    })
    .await??;

  Ok(Some(match heard {
    Some(heard) => LevelSoundReport::join(report, heard),
    None => report,
  }))
}
