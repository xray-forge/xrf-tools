use xray_editable_level::{
  EditableCustomObject, EditableLevelValue, EditableObjectPart, EditableObjectTransform, EditableSoundSourceObject,
};
use xray_level::{LevelSndStaticFile, LevelSndStaticSound, LevelSndStaticWindow};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector2d;

use crate::level_decompile_context::LevelDecompileContext;

/// Converts planted sounds between the scene's `sound_src.part` and `level.snd_static`.
pub struct LevelSoundSourceConversion;

impl LevelSoundSourceConversion {
  /// Decompiles `level.snd_static` into the sound source part, each sound a looped object named after its file.
  ///
  /// Distances are a new object's, since the file keeps none, and each window becomes saved seconds that export to the
  /// same milliseconds.
  ///
  /// # Errors
  ///
  /// Returns an error naming a sound whose window no saved seconds export to.
  pub fn decompile(
    file: &LevelSndStaticFile,
    context: &mut LevelDecompileContext,
  ) -> XrfResult<EditableObjectPart<EditableSoundSourceObject>> {
    let objects: Vec<EditableSoundSourceObject> = file
      .sounds
      .iter()
      .enumerate()
      .map(|(index, sound)| {
        let window = |window: &LevelSndStaticWindow, field: &str| {
          Self::get_seconds(window).ok_or_else(|| {
            XrfError::invalid(format!(
              "Static sound {index} '{}': no saved seconds export to its {field} window of {}..{} ms",
              sound.sound, window.from, window.to
            ))
          })
        };

        Ok(EditableSoundSourceObject {
          object: EditableCustomObject::new(
            context.names.get_next_after_file(&sound.sound),
            EditableObjectTransform::default(),
          ),
          sound: sound.sound.clone(),
          flags: EditableSoundSourceObject::LOOPED,
          position: sound.position,
          volume: sound.volume,
          frequency: sound.frequency,
          min_distance: EditableSoundSourceObject::DEFAULT_MIN_DISTANCE,
          max_distance: EditableSoundSourceObject::DEFAULT_MAX_DISTANCE,
          max_ai_distance: EditableSoundSourceObject::DEFAULT_MAX_AI_DISTANCE,
          random_pause: window(&sound.pause, "pause")?,
          active_time: window(&sound.active, "active")?,
          play_time: window(&sound.play, "play")?,
        })
      })
      .collect::<XrfResult<Vec<EditableSoundSourceObject>>>()?;

    Ok(EditableObjectPart::new(context.guid, objects))
  }

  /// Exports the part as `level.snd_static` (`ESoundSource::ExportGame`), or returns `None` for an empty part, for
  /// which the Build writes no file.
  pub fn export(part: &EditableObjectPart<EditableSoundSourceObject>) -> Option<LevelSndStaticFile> {
    (!part.objects.is_empty()).then(|| LevelSndStaticFile {
      sounds: part
        .objects
        .iter()
        .map(|object| LevelSndStaticSound {
          sound: object.sound.clone(),
          position: object.position,
          volume: object.volume,
          frequency: object.frequency,
          active: Self::get_window(&object.active_time),
          play: Self::get_window(&object.play_time),
          pause: Self::get_window(&object.random_pause),
        })
        .collect(),
    })
  }

  /// Converts a window from seconds to milliseconds as `ExportGame` does, `u32(seconds * 1000)` in `f32`.
  fn get_window(seconds: &Vector2d) -> LevelSndStaticWindow {
    LevelSndStaticWindow {
      from: Self::get_milliseconds(seconds.x),
      to: Self::get_milliseconds(seconds.y),
    }
  }

  fn get_milliseconds(seconds: f32) -> u32 {
    (seconds * 1000.0) as u32
  }

  /// Returns seconds that export to a window's milliseconds after the part's `%f` text, or `None` when none nearby do.
  fn get_seconds(window: &LevelSndStaticWindow) -> Option<Vector2d> {
    Some(Vector2d::new(
      Self::get_saved_seconds(window.from)?,
      Self::get_saved_seconds(window.to)?,
    ))
  }

  /// Returns saved seconds that export to `milliseconds`.
  ///
  /// The export truncates, so the plain quotient can fall a millisecond short (`0.511` exports as 510); its saved
  /// neighbours are tried too.
  fn get_saved_seconds(milliseconds: u32) -> Option<f32> {
    EditableLevelValue::get_saved_neighbours((f64::from(milliseconds) / 1000.0) as f32)
      .into_iter()
      .find(|seconds| Self::get_milliseconds(*seconds) == milliseconds)
  }
}
