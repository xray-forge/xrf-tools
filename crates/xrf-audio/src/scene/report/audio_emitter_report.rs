/// Playback state of one emitter of a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct AudioEmitterReport {
  pub id: u64,
  /// Linear gain after volume, fade and the distance curve, before walls, bus and the scene's fade.
  pub gain: f32,
  /// Share heard unobstructed, from 0 (wholly behind walls) to 1.
  pub occlusion: f32,
  /// Share the walls in the way let through in each band (below 800 Hz, to 8 kHz, above), from 0 to 1.
  pub transmission: [f32; 3],
  /// Gain of the send to the listener's reverb.
  pub reverb_send: f32,
  /// Whether it plays through the HRTF rather than panned.
  pub is_binaural: bool,
  /// Whether it holds a voice on the device.
  pub is_real: bool,
  /// Whether its sound is still being read.
  pub is_loading: bool,
  /// Times its voice was restarted at its due position after starving or ending early.
  pub restarts: u32,
}
