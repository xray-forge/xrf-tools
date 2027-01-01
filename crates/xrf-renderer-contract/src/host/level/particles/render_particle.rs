use xrf_math::glam::{Vec2, Vec3, Vec4};

/// Particle of a [`RenderParticleEffect`](crate::RenderParticleEffect), drawn as one sprite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderParticle {
  /// Middle of its sprite.
  pub position: Vec3,
  /// Turn of the sprite about its middle, in radians.
  pub rotation: f32,
  /// Width and height of the sprite, in metres.
  pub size: Vec2,
  /// Metres it moves a second, which may turn the sprite and stretch it.
  pub velocity: Vec3,
  /// Colour and opacity that the sprite's texture is multiplied by, each in `[0, 1]`.
  pub color: Vec4,
  /// Frame of the sprite's texture sheet, when it has one.
  pub frame: u32,
}
