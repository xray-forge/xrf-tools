use xrf_math::glam::{Vec3, Vec4};

/// `PAPI::Particle`: one live particle, in the space its effect was placed in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
  /// `rot.x`: the sprite's rotation in radians.
  pub rotation: f32,
  pub position: Vec3,
  /// `posB`: the position before the last move, used by collision and children's velocities.
  pub previous_position: Vec3,
  pub velocity: Vec3,
  pub size: Vec3,
  /// Red, green, blue and alpha in `0..=1`, rounded to bytes wherever the engine packs them.
  pub color: Vec4,
  /// Seconds lived, starting from the source's initial age.
  pub age: f32,
  /// Frame times 255, as the engine stores it in a `u16`.
  pub frame: u16,
  /// `ANIMATE_CCW`: whether its frames play backwards.
  pub is_reversed: bool,
}

impl Particle {
  /// Largest value of a packed colour channel.
  const CHANNEL: f32 = 255.0;

  /// Creates a particle at `position` moving at `velocity`: unit size, white, unrotated, of age zero, on its first
  /// frame and played forwards.
  pub fn born(position: Vec3, velocity: Vec3) -> Self {
    Self {
      rotation: 0.0,
      position,
      previous_position: position,
      velocity,
      size: Vec3::ONE,
      color: Vec4::ONE,
      age: 0.0,
      frame: 0,
      is_reversed: false,
    }
  }

  /// Floors each channel to a byte, clamps it, and returns it as a fraction: `color_rgba_f` then `Fcolor::set`.
  pub fn quantize_color(color: Vec4) -> Vec4 {
    (color * Self::CHANNEL)
      .floor()
      .clamp(Vec4::ZERO, Vec4::splat(Self::CHANNEL))
      / Self::CHANNEL
  }

  /// Returns the frame shown, `iFloor(frame / 255)`.
  pub fn get_frame_index(&self) -> u32 {
    (f32::from(self.frame) / Self::CHANNEL).floor() as u32
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::Vec4;

  use super::Particle;

  #[test]
  fn floors_a_colour_to_bytes_and_clamps_it() {
    let quantized: Vec4 = Particle::quantize_color(Vec4::new(0.5, 1.2, -0.1, 0.999));

    assert_eq!(quantized, Vec4::new(127.0 / 255.0, 1.0, 0.0, 254.0 / 255.0));
  }
}
