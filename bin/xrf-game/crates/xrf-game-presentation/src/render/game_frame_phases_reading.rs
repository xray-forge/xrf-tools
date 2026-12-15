use serde::Serialize;
use xrf_renderer_contract::RenderFramePhases;

/// Render thread phases as agents read them: each phase's mean milliseconds a frame over the report's span, named with
/// its unit, as [`RenderFramePhases`] keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameFramePhasesReading {
  /// Moving the cameras and weathers on, feeding the scenes and uploading arrived textures.
  pub(crate) update_ms: f32,
  /// Waiting for the window's next image.
  pub(crate) acquire_ms: f32,
  /// Asking for what each view draws with.
  pub(crate) load_ms: f32,
  /// Readying the frame: uniforms, culling arguments, lights, particles and water.
  pub(crate) prepare_ms: f32,
  /// Recording the level's passes and the window's own.
  pub(crate) record_ms: f32,
  /// Readying the window pass's pipelines.
  pub(crate) compose_ms: f32,
  /// Encoding what was recorded into the graphics API's commands.
  pub(crate) encode_ms: f32,
  /// Handing the encoded frame to the queue.
  pub(crate) submit_ms: f32,
  /// Presenting it.
  pub(crate) present_ms: f32,
}

impl GameFramePhasesReading {
  /// Creates the reading of `phases`.
  pub fn of(phases: &RenderFramePhases) -> Self {
    Self {
      update_ms: phases.update,
      acquire_ms: phases.acquire,
      load_ms: phases.load,
      prepare_ms: phases.prepare,
      record_ms: phases.record,
      compose_ms: phases.compose,
      encode_ms: phases.encode,
      submit_ms: phases.submit,
      present_ms: phases.present,
    }
  }
}
