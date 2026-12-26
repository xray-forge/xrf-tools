use audionimbus::{CoordinateSystem, Point, Vector3};
use xrf_audio_scene::AudioListener;

/// Conversion from the game's left-handed space (`x` right, `y` up, `z` ahead) to Steam Audio's right-handed one, whose
/// listener looks along `-z`, by flipping `z`.
pub(crate) struct SteamSpace;

impl SteamSpace {
  pub(crate) fn convert_point([x, y, z]: [f32; 3]) -> Point {
    Point::new(x, y, -z)
  }

  /// Converts the listener's position and axes.
  pub(crate) fn convert_listener(listener: &AudioListener) -> CoordinateSystem {
    let [ux, uy, uz] = listener.up;
    let [fx, fy, fz] = listener.forward;
    // In the game's space, up crossed with ahead points right.
    let right: [f32; 3] = [uy * fz - uz * fy, uz * fx - ux * fz, ux * fy - uy * fx];

    CoordinateSystem {
      right: Vector3::new(right[0], right[1], -right[2]),
      up: Vector3::new(ux, uy, -uz),
      ahead: Vector3::new(fx, fy, -fz),
      origin: Self::convert_point(listener.position),
    }
  }

  /// Converts a source at `position`, with Steam Audio's own axes.
  pub(crate) fn convert_source(position: [f32; 3]) -> CoordinateSystem {
    CoordinateSystem {
      origin: Self::convert_point(position),
      ..CoordinateSystem::default()
    }
  }
}
