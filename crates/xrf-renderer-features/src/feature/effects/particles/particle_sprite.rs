use xrf_math::EPS_S;
use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
use xrf_renderer_contract::{
  CameraView, RenderParticle, RenderParticleAlignment, RenderParticleSprite, RenderParticleTextureSheet,
};

use crate::feature::effects::particles::particle_vertex::ParticleVertex;
use crate::pass::view::first_person_lens::FirstPersonLens;

/// Builder of the quads of an effect's particles, turned to one view's camera or along each particle's path.
pub(crate) struct ParticleSprite {
  /// Screen axes of the camera, and the direction it looks in.
  screen: SpriteAxes,
  direction: Vec3,
  /// Projection of the quads' corners into the view.
  view_projection: Mat4,
  /// Flags of every corner (`ParticleVertex::flags`).
  flags: u32,
}

/// Directions of a sprite's top and right.
#[derive(Clone, Copy)]
struct SpriteAxes {
  top: Vec3,
  right: Vec3,
}

/// Opposite corners of a sprite's frame in its texture.
#[derive(Clone, Copy)]
struct SpriteFrame {
  left_top: Vec2,
  right_bottom: Vec2,
}

/// Scale of a colour channel in a vertex.
const CHANNEL: f32 = 255.0;

/// Cosine of the angle to the vertical past which a particle's path counts as vertical.
const VERTICAL: f32 = 0.99;

impl ParticleSprite {
  /// Creates the sprites for `view`'s own lens, with its screen axes and direction.
  pub(crate) fn new(view: &CameraView) -> Self {
    let camera: Mat4 = view.view.inverse();

    Self {
      screen: SpriteAxes {
        top: camera.y_axis.truncate(),
        right: camera.x_axis.truncate(),
      },
      direction: -camera.z_axis.truncate(),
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

  /// Appends the quads of `particles` drawn with `sprite`, four corners a particle, each naming `surface`.
  pub(crate) fn push(
    &self,
    particles: &[RenderParticle],
    sprite: &RenderParticleSprite,
    surface: u32,
    vertices: &mut Vec<ParticleVertex>,
  ) {
    for particle in particles {
      let frame: SpriteFrame = Self::find_frame(sprite.sheet, particle.frame);
      let speed: f32 = particle.velocity.length();
      let mut radius: Vec2 = particle.size * 0.5;

      if let Some(scale) = sprite.velocity_scale {
        radius += scale * speed;
      }

      let axes: SpriteAxes = self.turn(sprite.alignment, particle.velocity, speed);

      self.fill(vertices, particle, axes, frame, radius, surface);
    }
  }

  /// Returns where frame `index` of `sheet` is, or the whole texture without a sheet.
  fn find_frame(sheet: Option<RenderParticleTextureSheet>, index: u32) -> SpriteFrame {
    let Some(sheet) = sheet else {
      return SpriteFrame {
        left_top: Vec2::ZERO,
        right_bottom: Vec2::ONE,
      };
    };
    let column: u32 = index % sheet.columns;
    let row: u32 = index / sheet.columns;
    let left_top: Vec2 = Vec2::new(column as f32, row as f32) * sheet.frame_size;

    SpriteFrame {
      left_top,
      right_bottom: left_top + sheet.frame_size,
    }
  }

  /// Returns the axes of a sprite whose particle moves at `velocity`, `speed` long.
  fn turn(&self, alignment: RenderParticleAlignment, velocity: Vec3, speed: f32) -> SpriteAxes {
    let is_moving: bool = speed >= EPS_S;

    match alignment {
      RenderParticleAlignment::Camera => self.screen,
      RenderParticleAlignment::Velocity {
        still_top,
        still_right: Some(still_right),
        ..
      } if !is_moving => SpriteAxes {
        top: still_top,
        right: still_right,
      },
      RenderParticleAlignment::Velocity {
        is_facing_velocity: true,
        ..
      } if is_moving => {
        let forward: Vec3 = velocity / speed;
        let up: Vec3 = if Vec3::Y.dot(forward).abs() > VERTICAL {
          Vec3::NEG_Z
        } else {
          Vec3::Y
        };
        let right: Vec3 = forward.cross(up).normalize();

        SpriteAxes {
          top: right.cross(forward).normalize(),
          right,
        }
      }
      RenderParticleAlignment::Velocity { still_top, .. } => {
        let top: Vec3 = if is_moving { velocity / speed } else { still_top };

        SpriteAxes {
          top,
          right: Self::normalize_safe(self.direction.cross(top)),
        }
      }
    }
  }

  /// Fills the quad's corners along two axes, turned by the particle's rotation, in the index buffer's order.
  fn fill(
    &self,
    vertices: &mut Vec<ParticleVertex>,
    particle: &RenderParticle,
    SpriteAxes { top, right }: SpriteAxes,
    SpriteFrame { left_top, right_bottom }: SpriteFrame,
    radius: Vec2,
    surface: u32,
  ) {
    let (sin, cos) = particle.rotation.sin_cos();
    let along_right: Vec3 = (top * sin + right * cos) * radius.x;
    let along_top: Vec3 = (top * cos - right * sin) * radius.y;
    let to_left_top: Vec3 = along_top - along_right;
    let to_right_top: Vec3 = along_top + along_right;
    let color: u32 = Self::pack_color(particle.color);
    let corner = |offset: Vec3, uv: Vec2| ParticleVertex {
      position: particle.position + offset,
      color,
      uv,
      surface,
      flags: self.flags,
    };

    vertices.push(corner(-to_right_top, Vec2::new(left_top.x, right_bottom.y)));
    vertices.push(corner(to_left_top, left_top));
    vertices.push(corner(-to_left_top, right_bottom));
    vertices.push(corner(to_right_top, Vec2::new(right_bottom.x, left_top.y)));
  }

  /// Packs a colour for `unpack4x8unorm`, each channel rounded to the nearest byte.
  fn pack_color(color: Vec4) -> u32 {
    let bytes: [u8; 4] = (color.clamp(Vec4::ZERO, Vec4::ONE) * CHANNEL)
      .round()
      .to_array()
      .map(|channel| channel as u8);

    u32::from_le_bytes(bytes)
  }

  /// Returns a vector of length one along `vector`, or `vector` itself when it is too short to have a direction.
  fn normalize_safe(vector: Vec3) -> Vec3 {
    let length_squared: f32 = vector.length_squared();

    if length_squared > f32::MIN_POSITIVE {
      vector * (1.0 / length_squared).sqrt()
    } else {
      vector
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam;
  use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
  use xrf_renderer_contract::{CameraView, RenderParticle, RenderParticleAlignment, RenderParticleSprite};

  use super::{ParticleSprite, SpriteAxes};
  use crate::feature::effects::particles::particle_vertex::ParticleVertex;

  // Seen by a camera at the origin that looks along `-z`.
  fn turn(alignment: RenderParticleAlignment, velocity: Vec3) -> SpriteAxes {
    let sprites: ParticleSprite =
      ParticleSprite::new(&CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, 0.1, 100.0));
    let mut corners: Vec<ParticleVertex> = Vec::new();

    sprites.push(
      &[RenderParticle {
        position: Vec3::ZERO,
        rotation: 0.0,
        size: Vec2::ONE,
        velocity,
        color: Vec4::ONE,
        frame: 0,
      }],
      &RenderParticleSprite {
        material: Default::default(),
        alignment,
        velocity_scale: None,
        sheet: None,
      },
      0,
      &mut corners,
    );

    // Left bottom, left top, right bottom, right top.
    SpriteAxes {
      top: corners[1].position - corners[0].position,
      right: corners[2].position - corners[0].position,
    }
  }

  fn assert_turned(turned: SpriteAxes, top: Vec3, right: Vec3) {
    assert!(
      turned.top.abs_diff_eq(top, 1e-6) && turned.right.abs_diff_eq(right, 1e-6),
      "top {}, right {}",
      turned.top,
      turned.right
    );
  }

  #[test]
  fn turns_a_sprite_to_the_camera() {
    assert_turned(turn(RenderParticleAlignment::Camera, Vec3::X), Vec3::Y, Vec3::X);
  }

  #[test]
  fn turns_a_moving_sprite_along_its_path_and_to_the_camera_about_it() {
    let alignment: RenderParticleAlignment = RenderParticleAlignment::Velocity {
      is_facing_velocity: false,
      still_top: Vec3::Y,
      still_right: None,
    };

    assert_turned(turn(alignment, Vec3::X * 3.0), Vec3::X, Vec3::NEG_Y);
    assert_turned(turn(alignment, Vec3::ZERO), Vec3::Y, Vec3::X);
  }

  #[test]
  fn turns_a_sprite_that_faces_its_path_upright_and_lays_a_still_one_as_told() {
    let alignment: RenderParticleAlignment = RenderParticleAlignment::Velocity {
      is_facing_velocity: true,
      still_top: Vec3::X,
      still_right: Some(Vec3::Z),
    };

    assert_turned(turn(alignment, Vec3::NEG_Z), Vec3::Y, Vec3::X);
    assert_turned(turn(alignment, Vec3::ZERO), Vec3::X, Vec3::Z);
  }

  #[test]
  fn takes_the_axes_of_the_camera() {
    let sprites: ParticleSprite = ParticleSprite::new(&CameraView::new(
      Vec3::ZERO,
      glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::X, Vec3::Y),
      60.0,
      1.0,
      0.1,
      100.0,
    ));

    assert!((sprites.direction - Vec3::X).length() < 1e-6);
    assert!((sprites.screen.top - Vec3::Y).length() < 1e-6);
    assert!((sprites.screen.right - Vec3::Z).length() < 1e-6);
  }
}
