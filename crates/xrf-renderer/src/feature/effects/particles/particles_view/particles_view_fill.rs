use std::ops::Range;

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{CameraFrustum, CameraView, EngineSpace, RenderViewOptions};

use crate::feature::effects::particles::particle_batch::ParticleBatch;
use crate::feature::effects::particles::particle_sprite::ParticleSprite;
use crate::feature::effects::particles::particle_vertex::ParticleVertex;
use crate::feature::effects::particles::particles_view::ParticlesView;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::pass::view::first_person_lens::FirstPersonLens;
use crate::scene::level::particles::level_particles::LevelParticles;
use crate::scene::level::particles::particle_blend::ParticleBlend;
use crate::scene::level::particles::particle_effect_draw::ParticleEffectDraw;

/// Effect a view draws: its distance from the eye, and the sprites that fill its quads.
struct DrawnEffect<'a> {
  distance_squared: f32,
  draw: ParticleEffectDraw<'a>,
  sprite: &'a ParticleSprite,
}

impl ParticlesView {
  /// Fills the quads with the effects of `particles` in the view's camera, far to near, after `LevelParticles::settle`;
  /// none while the view draws no particles.
  ///
  /// A first-person effect is always filled where the view has a `first_person` lens, which can see outside the
  /// camera's frustum, and skipped where it has none.
  pub(crate) fn fill(
    &mut self,
    particles: &LevelParticles,
    view: &CameraView,
    first_person: Option<FirstPersonLens>,
    options: &RenderViewOptions,
  ) {
    self.clear();

    if !options.show.is_particled || !options.mode.is_lit {
      return;
    }

    let eye: Vec3 = EngineSpace::mirror(view.position);
    let frustum: CameraFrustum = view.get_frustum();
    let world_sprite: ParticleSprite = ParticleSprite::new(view);
    let first_person_sprite: Option<ParticleSprite> =
      first_person.map(|lens| ParticleSprite::new_first_person(view, lens));
    let mut drawn: Vec<DrawnEffect<'_>> = Vec::new();

    for draw in particles.list_effects() {
      let ParticleEffectDraw {
        effect,
        surface,
        is_first_person,
        ..
      } = draw;
      let sprite: &ParticleSprite = match (is_first_person, &first_person_sprite) {
        (false, _) => &world_sprite,
        (true, Some(sprite)) => sprite,
        (true, None) => continue,
      };
      let is_drawing: bool = surface.blend.is_some() || surface.is_distorting;

      if is_drawing
        && !effect.get_pool().is_empty()
        && (is_first_person || LevelParticles::is_in_view(&frustum, effect.get_bounds()))
      {
        let (center, _) = effect.get_bounds().get_sphere();

        drawn.push(DrawnEffect {
          distance_squared: center.distance_squared(eye),
          draw,
          sprite,
        });
      }
    }

    // Sorted far to near, as `mapSorted` draws blended effects and `mapDistort` distorting ones.
    drawn.sort_by(|a, b| b.distance_squared.total_cmp(&a.distance_squared));

    for DrawnEffect { draw, sprite, .. } in drawn {
      self.push_effect(sprite, draw);
    }
  }

  /// Forgets last frame's quads.
  fn clear(&mut self) {
    self.vertices.clear();
    self.batches.clear();
    self.blended_tiles = ScreenTiles::default();
    self.distortion_runs.clear();
    self.distortion_tiles = ScreenTiles::default();
    self.distortion_slots.clear();
    self.drawn = 0;
  }

  /// Appends an effect's quads as `sprite` faces them: to a batch of its blend where its surface blends, and to a
  /// distortion run where it distorts and a quad reaches the screen.
  fn push_effect(
    &mut self,
    sprite: &ParticleSprite,
    ParticleEffectDraw {
      effect,
      surface,
      surface_index,
      ..
    }: ParticleEffectDraw<'_>,
  ) {
    let (blend, is_distorting): (Option<ParticleBlend>, bool) = (surface.blend, surface.is_distorting);
    let first: u32 = self.vertices.len() as u32 / ParticleVertex::CORNERS;

    sprite.push(effect, surface_index, &mut self.vertices);

    let end: u32 = self.vertices.len() as u32 / ParticleVertex::CORNERS;

    if let Some(blend) = blend {
      self.cover_blended(sprite.get_view_projection(), first..end);

      match self.batches.last_mut() {
        Some(last) if last.blend == blend && last.first + last.count == first => last.count = end - last.first,
        _ => self.batches.push(ParticleBatch {
          blend,
          first,
          count: end - first,
        }),
      }
    }

    if is_distorting && self.cover_distortion(sprite.get_view_projection(), first..end) {
      match self.distortion_runs.last_mut() {
        Some(last) if last.end == first => last.end = end,
        _ => self.distortion_runs.push(first..end),
      }

      if !self.distortion_slots.contains(&surface.record.distortion) {
        self.distortion_slots.push(surface.record.distortion);
      }
    }

    self.drawn += 1;
  }

  /// Marks the tiles the box around `quads` may touch on the screen of `view_projection`.
  fn cover_blended(&mut self, view_projection: Mat4, quads: Range<u32>) {
    let corners: Range<usize> =
      (quads.start * ParticleVertex::CORNERS) as usize..(quads.end * ParticleVertex::CORNERS) as usize;
    let (low, high): (Vec3, Vec3) = self.vertices[corners]
      .iter()
      .fold((Vec3::MAX, Vec3::MIN), |(low, high), corner| {
        (low.min(corner.position), high.max(corner.position))
      });

    if low.cmple(high).all() {
      self.blended_tiles.cover_box(view_projection, low, high);
    }
  }

  /// Marks the tiles `quads` touch on the screen of `view_projection`, and returns whether any does.
  fn cover_distortion(&mut self, view_projection: Mat4, quads: Range<u32>) -> bool {
    let corners: usize = ParticleVertex::CORNERS as usize;
    let mut tiles: ScreenTiles = ScreenTiles::default();

    for quad in self.vertices[quads.start as usize * corners..quads.end as usize * corners].chunks_exact(corners) {
      let points: [Vec3; 4] = std::array::from_fn(|corner| quad[corner].position);

      tiles.cover_hull(view_projection, &points);
    }

    self.distortion_tiles.cover_tiles(&tiles);

    !tiles.is_empty()
  }
}
