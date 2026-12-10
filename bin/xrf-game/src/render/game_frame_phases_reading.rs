use serde::Serialize;
use xrf_renderer_contract::RenderFramePhases;

/// Render thread phases as agents read them: each phase's mean milliseconds a frame over the report's span, named with
/// its unit, as [`RenderFramePhases`] keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameFramePhasesReading {
  /// Moving the cameras and weathers on, feeding the scenes and uploading arrived textures.
  pub update_ms: f32,
  /// Waiting for the window's next image.
  pub acquire_ms: f32,
  /// Asking for what each view draws with.
  pub load_ms: f32,
  /// Readying the frame: uniforms, culling arguments, lights, particles and water.
  pub prepare_ms: f32,
  /// Recording the level's passes and the window's own.
  pub record_ms: f32,
  /// Readying the window pass's pipelines.
  pub compose_ms: f32,
  /// Encoding what was recorded into the graphics API's commands.
  pub encode_ms: f32,
  /// Handing the encoded frame to the queue.
  pub submit_ms: f32,
  /// Presenting it.
  pub present_ms: f32,
}

impl GameFramePhasesReading {
  /// Creates the reading of `phases`.
  pub(crate) fn of(phases: &RenderFramePhases) -> Self {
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
