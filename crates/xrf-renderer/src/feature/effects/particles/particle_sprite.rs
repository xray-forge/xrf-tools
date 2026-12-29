use std::f32::consts::FRAC_PI_2;

use xray_particles::ParticleEffectFlags;
use xrf_math::EPS_S;
use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
use xrf_particles::{Particle, ParticleEffectInstance};
use xrf_renderer_contract::{CameraView, EngineSpace};

use crate::feature::effects::particles::particle_vertex::ParticleVertex;
use crate::pass::view::first_person_lens::FirstPersonLens;

/// Quad builder for an effect's particles (`CParticleEffect::ParticleRenderStream`).
///
/// Quads are filled in engine space as `FillSprite` does, facing the camera or aligned to the particle's path, then
/// mirrored into renderer space.
pub(crate) struct ParticleSprite {
  /// `Device.vCameraTop`, `vCameraRight` and `vCameraDirection`, in engine space.
  top: Vec3,
  right: Vec3,
  direction: Vec3,
  /// Projection of the quads' corners into the view.
  view_projection: Mat4,
  /// Flags of every corner (`ParticleVertex::flags`).
  flags: u32,
}

/// Default of `m_APDefaultRotation`: the angles of a still particle aligned to its path.
const DEFAULT_ALIGNMENT: Vec3 = Vec3::new(-FRAC_PI_2, 0.0, 0.0);

/// Scale of a colour channel in `FVF::LIT`.
const CHANNEL: f32 = 255.0;

impl ParticleSprite {
  /// Creates the sprites for `view`'s own lens, with its screen axes and direction.
  pub(crate) fn new(view: &CameraView) -> Self {
    let camera: Mat4 = view.view.inverse();

    Self {
      top: EngineSpace::mirror(camera.y_axis.truncate()),
      right: EngineSpace::mirror(camera.x_axis.truncate()),
      direction: EngineSpace::mirror(-camera.z_axis.truncate()),
      view_projection: view.get_view_projection(),
      flags: 0,
    }
  }

  /// Creates the sprites for `view`'s first-person `lens`.
  pub(crate) fn new_first_person(view: &CameraView, lens: FirstPersonLens) -> Self {
    Self {
      view_projection: lens.get_view_projection(view),
      flags: ParticleVertex::IS_FIRST_PERSON,
      ..Self::new(view)
    }
  }

  /// Returns the projection of the quads' corners into the view.
  pub(crate) fn get_view_projection(&self) -> Mat4 {
    self.view_projection
  }

  /// Appends an effect's quads, four corners a particle, each naming `surface`.
  pub(crate) fn push(&self, effect: &ParticleEffectInstance, surface: u32, vertices: &mut Vec<ParticleVertex>) {
    let definition = effect.get_definition();
    let flags: ParticleEffectFlags = effect.get_flags();
    let alignment: Vec3 = definition.rotation.as_ref().map_or(DEFAULT_ALIGNMENT, Vec3::from);
    let velocity_scale: Vec3 = definition.velocity_scale.as_ref().map_or(Vec3::ZERO, Vec3::from);

    for m in effect.get_pool().get_particles() {
      let (lt, rb) = match &definition.frame {
        Some(frame) if flags.is(ParticleEffectFlags::FRAMED) => {
          let index: u32 = m.get_frame_index();
          let dimension: u32 = frame.frame_dimension_x.max(1);
          let size: Vec2 = Vec2::from(frame.texture_size);
          let lt: Vec2 = Vec2::new((index % dimension) as f32, (index / dimension) as f32) * size;

          (lt, lt + size)
        }
        _ => (Vec2::ZERO, Vec2::ONE),
      };
      let mut radius: Vec2 = Vec2::new(m.size.x, m.size.y) * 0.5;
      let speed: f32 = m.velocity.length();

      if flags.is(ParticleEffectFlags::VELOCITY_SCALE) {
        radius += Vec2::new(velocity_scale.x, velocity_scale.y) * speed;
      }

      let (top, right): (Vec3, Vec3) = if flags.is(ParticleEffectFlags::ALIGN_TO_PATH) {
        if speed < EPS_S && flags.is(ParticleEffectFlags::WORLD_ALIGN) {
          let basis: [Vec3; 3] = Self::set_xyz(alignment);

          (basis[2], basis[0])
        } else if speed >= EPS_S && flags.is(ParticleEffectFlags::FACE_ALIGN) {
          let k: Vec3 = m.velocity / speed;
          let up: Vec3 = if Vec3::Y.dot(k).abs() > 0.99 { Vec3::Z } else { Vec3::Y };
          let i: Vec3 = up.cross(k).normalize();

          (k.cross(i).normalize(), i)
        } else {
          let direction: Vec3 = if speed >= EPS_S {
            m.velocity / speed
          } else {
            Self::from_heading_pitch(-alignment.y, -alignment.x)
          };

          (direction, Self::normalize_safe(direction.cross(self.direction)))
        }
      } else {
        (self.top, self.right)
      };

      self.fill(vertices, m, (top, right), (lt, rb), radius, surface);
    }
  }

  /// Fills the quad's corners along two axes, turned by the rotation, in `QuadIB`'s order (`FillSprite`).
  fn fill(
    &self,
    vertices: &mut Vec<ParticleVertex>,
    m: &Particle,
    (top, right): (Vec3, Vec3),
    (lt, rb): (Vec2, Vec2),
    radius: Vec2,
    surface: u32,
  ) {
    let (sin, cos) = m.rotation.sin_cos();
    let along_right: Vec3 = (top * sin + right * cos) * radius.x;
    let along_top: Vec3 = (top * cos - right * sin) * radius.y;
    let a: Vec3 = along_top - along_right;
    let b: Vec3 = along_top + along_right;
    let color: u32 = Self::pack_color(m);
    let corner = |offset: Vec3, uv: Vec2| ParticleVertex {
      position: EngineSpace::mirror(m.position + offset),
      color,
      uv,
      surface,
      flags: self.flags,
    };

    vertices.push(corner(-b, Vec2::new(lt.x, rb.y)));
    vertices.push(corner(a, lt));
    vertices.push(corner(-a, rb));
    vertices.push(corner(b, Vec2::new(rb.x, lt.y)));
  }

  /// Packs the colour for `unpack4x8unorm`, each channel rounded to the nearest byte.
  fn pack_color(m: &Particle) -> u32 {
    let bytes: [u8; 4] = (m.color.clamp(Vec4::ZERO, Vec4::ONE) * CHANNEL)
      .round()
      .to_array()
      .map(|channel| channel as u8);

    u32::from_le_bytes(bytes)
  }

  /// Returns the `i`, `j` and `k` axes of `Fmatrix::setXYZ`, which is `setHPB(y, x, z)`.
  fn set_xyz(angles: Vec3) -> [Vec3; 3] {
    let (sh, ch) = angles.y.sin_cos();
    let (sp, cp) = angles.x.sin_cos();
    let (sb, cb) = angles.z.sin_cos();
    let (cc, cs, sc, ss) = (ch * cb, ch * sb, sh * cb, sh * sb);

    [
      Vec3::new(cc - sp * ss, -cp * sb, sp * cs + sc),
      Vec3::new(sp * sc + cs, cp * cb, ss - sp * cc),
      Vec3::new(-cp * sh, sp, cp * ch),
    ]
  }

  /// Returns the direction of a heading and pitch (`Fvector::setHP`).
  fn from_heading_pitch(heading: f32, pitch: f32) -> Vec3 {
    let (sh, ch) = heading.sin_cos();
    let (sp, cp) = pitch.sin_cos();

    Vec3::new(-cp * sh, sp, cp * ch)
  }

  /// Normalizes a vector as `Fvector::normalize_safe` does.
  fn normalize_safe(vector: Vec3) -> Vec3 {
    let length_sqr: f32 = vector.length_squared();

    if length_sqr > f32::MIN_POSITIVE {
      vector * (1.0 / length_sqr).sqrt()
    } else {
      vector
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam;
  use xrf_math::glam::Vec3;
  use xrf_renderer_contract::CameraView;

  use super::ParticleSprite;

  #[test]
  fn takes_the_cameras_axes_into_engine_space() {
    // Renderer `-z` is engine `+z`.
    let sprite: ParticleSprite = ParticleSprite::new(&CameraView::new(
      Vec3::ZERO,
      glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::Y),
      60.0,
      1.0,
      0.1,
      100.0,
    ));

    assert!((sprite.direction - Vec3::Z).length() < 1e-6);
    assert!((sprite.top - Vec3::Y).length() < 1e-6);
    assert!((sprite.right - Vec3::X).length() < 1e-6);
  }

  #[test]
  fn stands_set_xyz_of_nothing_as_the_identity() {
    assert_eq!(ParticleSprite::set_xyz(Vec3::ZERO), [Vec3::X, Vec3::Y, Vec3::Z]);
  }
}
