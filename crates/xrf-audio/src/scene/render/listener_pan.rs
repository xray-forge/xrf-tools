use xrf_audio_scene::AudioListener;
use xrf_math::glam::Vec3;

/// Equal-power panning of a mono source by its side of the listener. A source ahead plays at half power in each output,
/// as a stereo device's default panning places it. A stereo source is not panned.
pub(crate) struct ListenerPan;

impl ListenerPan {
  /// Gain of each output for a centred source, `cos(π/4)`.
  const CENTRE: f32 = std::f32::consts::FRAC_1_SQRT_2;

  /// Returns the left and right gains of a mono source at `position`, which is relative to the listener for a 2D one. A
  /// source at the listener is centred.
  pub(crate) fn of(listener: &AudioListener, position: [f32; 3], is_2d: bool) -> [f32; 2] {
    // A 2D source's position is in the listener's own axes: right along `x`, ahead along `z`.
    let (across, ahead): (f32, f32) = if is_2d {
      (position[0], position[2])
    } else {
      let offset: Vec3 = Vec3::from(position) - Vec3::from(listener.position);
      let forward: Vec3 = Vec3::from(listener.forward);

      // In the game's left-handed space, up crossed with ahead points right.
      (offset.dot(Vec3::from(listener.up).cross(forward)), offset.dot(forward))
    };

    Self::place(across, across.hypot(ahead))
  }

  /// Returns the gains of a source `level` metres away on the listener's plane and `across` metres to the right.
  fn place(across: f32, level: f32) -> [f32; 2] {
    if level <= f32::EPSILON {
      return [Self::CENTRE, Self::CENTRE];
    }

    let side: f32 = (across / level).clamp(-1.0, 1.0);
    let angle: f32 = (side + 1.0) * std::f32::consts::FRAC_PI_4;

    [angle.cos(), angle.sin()]
  }
}
