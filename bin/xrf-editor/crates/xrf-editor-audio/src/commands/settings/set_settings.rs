use tauri::State;
use xrf_audio::AudioServer;
use xrf_editor_core::TauriResult;

use crate::focus::AudioFocus;
use crate::settings::{AudioSettings, AudioSettingsStore};

/// Applies `settings`, stores them for the next run and returns them as stored, with every volume clamped to its range.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "set_settings")]
pub(crate) fn audio_set_settings(
  store: State<'_, AudioSettingsStore>,
  server: State<'_, AudioServer>,
  focus: State<'_, AudioFocus>,
  settings: AudioSettings,
) -> TauriResult<AudioSettings> {
  let previous: AudioSettings = store.get();
  // Settings the disk refused still apply for this run.
  let kept: TauriResult<AudioSettings> = store.set(&settings);
  let current: AudioSettings = store.get();

  if current.output != previous.output
    && let Some(output) = server.get_output()
  {
    output.choose(current.output);
  }

  if current.spatialization != previous.spatialization {
    server.set_spatialization(current.spatialization);
  }

  focus.apply(&server, &store);

  kept
}
