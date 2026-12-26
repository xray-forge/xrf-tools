use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::CameraView;

use crate::lighting::sun::sun_aim::SunAim;
use crate::lighting::sun::sun_cascade_basis::SunCascadeBasis;
use crate::lighting::sun::sun_cascade_placement::SunCascadePlacement;
use crate::lighting::sun::sun_level_extent::SunLevelExtent;
use crate::lighting::sun::sun_view_rays::SunViewRays;
use crate::scene::static_scene::static_depth_range::StaticDepthRange;

/// Least depth of a cascade's map below its centre, in widths: the engine's `1.41421 * map_size`.
const DEPTH: f32 = std::f32::consts::SQRT_2;

/// Step in widths to which a cascade's place along the light is rounded, so small moves along the light keep the map.
const DEPTH_STEP: f32 = 1.0 / 16.0;

/// Distance in widths that a cascade may move from its drawn map and still wait for its turn to be redrawn.
const DRIFT: f32 = 1.0 / 16.0;

/// Texels that the end of the longest shadow may move as the sun turns before the map is out of date.
///
/// A running clock turns the light a little every frame, which would otherwise redraw every cascade.
const TURN_TEXELS: f32 = 0.5;

/// Share of the turn a map holds through that it is drawn ahead of a turning sun: it is then right half way through its
/// time and errs by no more at either end, so it holds nearly twice as long. Short of the whole, for rounding.
const LEAD: f32 = 0.9;

/// One cascade of the sun's shadow: a square of the level seen from the sun.
///
/// It is placed every frame as in the engine (`compute_caster_model_fixed`), then snapped to whole texels of its map,
/// so its edges do not shimmer as the camera moves.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SunCascade {
  /// Camera of the map, looking along the light over the width of the square, with reversed depth.
  pub view: CameraView,
  /// Side of a texel of the map, in metres.
  pub texel: f32,
  /// Version of the placement, raised whenever the map moves, so its casters are culled and drawn again.
  pub version: u64,
  /// Reach of the map from the centre of its square towards the sun, in metres, past the farthest caster.
  back: f32,
  /// Length in metres of the longest shadow the map may show, bounded by the level's height and by `back`.
  shadow_length: f32,
  /// Depth of the map along the light from its camera, in metres.
  far: f32,
  /// Direction of the sun when it was fitted, which the light it is drawn for may lead.
  sun: Vec3,
  /// Last fit: the place, width and resolution of the square, the level's span along the light, and the light.
  key: [f32; 10],
}

impl Default for SunCascade {
  fn default() -> Self {
    Self {
      view: CameraView {
        position: Vec3::ZERO,
        view: Mat4::IDENTITY,
        projection: Mat4::IDENTITY,
      },
      texel: 0.0,
      version: 0,
      back: 0.0,
      shadow_length: 0.0,
      far: 0.0,
      sun: Vec3::ZERO,
      key: [f32::NAN; 10],
    }
  }
}

impl SunCascade {
  /// Fits the cascade to the camera, from where the edges of the view left the cascade before it, and advances the
  /// edges.
  ///
  /// With parallel rays, as for a level map, it is centred on the box of the view, which a width of the box's diagonal
  /// covers for any light.
  ///
  /// `aim` is the light it is fitted under, `width` and `resolution` are the side of the map in metres and texels, and
  /// `level` is the level's extent along the light it is drawn for and up.
  pub(crate) fn fit(
    &mut self,
    camera: &CameraView,
    rays: &mut SunViewRays,
    aim: SunAim,
    width: f32,
    resolution: u32,
    level: SunLevelExtent,
  ) {
    let basis: SunCascadeBasis = SunCascadeBasis::new(aim.light);
    let look: Vec3 = -camera.view.inverse().z_axis.truncate().normalize_or_zero();
    // As in the engine, the square starts centred on the camera and is then moved across the light.
    let near: [_; 4] = rays.near;
    let center: Vec3 = if camera.is_orthographic() {
      let (near_plane, far_plane): (f32, f32) = camera.get_depth_range();

      camera.position + look * f32::midpoint(near_plane, far_plane)
    } else {
      SunCascadePlacement::place(camera.position, look, &mut rays.rays, &near, &basis, width)
    };
    let texel: f32 = width / resolution.max(1) as f32;
    let step: f32 = width * DEPTH_STEP;
    let x: f32 = (center.dot(basis.right) / texel).round() * texel;
    let y: f32 = (center.dot(basis.up) / texel).round() * texel;
    let z: f32 = (center.dot(basis.light) / step).round() * step;
    let half: f32 = width / 2.0;
    let StaticDepthRange { nearest, farthest } = level.along;
    // Each end gets a step more than the rounding can stray. The map reaches to the level's nearest end towards the sun
    // and to its farthest end below the centre, by the engine's margin at least, so a camera high above the level still
    // has its ground in the map.
    let back: f32 = (z - nearest).max(0.0) + step;
    let far: f32 = back + (farthest - z).max(DEPTH * width) + step;
    let snapped: Vec3 = basis.right * x + basis.up * y + basis.light * z;
    let eye: Vec3 = snapped - basis.light * back;
    let key: [f32; 10] = [
      x,
      y,
      z,
      width,
      resolution as f32,
      nearest,
      farthest,
      basis.light.x,
      basis.light.y,
      basis.light.z,
    ];

    if key != self.key {
      self.key = key;
      self.version += 1;
    }

    self.texel = texel;
    self.back = back;
    self.shadow_length = level.get_shadow_length(basis.light).min(back);
    self.far = far;
    self.sun = aim.sun.try_normalize().unwrap_or(Vec3::NEG_Y);
    self.view = CameraView {
      position: eye,
      view: glam::camera::rh::view::look_at_mat4(eye, snapped, basis.up),
      // Swapped near and far planes reverse the depth, as in the camera's projection.
      projection: glam::camera::rh::proj::directx::orthographic(-half, half, -half, half, far, 0.0),
    };
  }

  /// Returns how many radians ahead of a turning sun a map `width` metres and `resolution` texels across is drawn, where
  /// the level's longest shadow is `shadow_length` metres.
  pub(crate) fn get_lead(width: f32, resolution: u32, shadow_length: f32) -> f32 {
    LEAD * Self::get_turn_most(width / resolution.max(1) as f32, shadow_length)
  }

  /// Returns the radians the light may turn from a map's before the end of a shadow moves `TURN_TEXELS` texels.
  fn get_turn_most(texel: f32, shadow_length: f32) -> f32 {
    TURN_TEXELS * texel / shadow_length.max(1.0)
  }

  /// Returns whether a map drawn at `drawn` is still close enough to this fit to wait for its turn to be redrawn.
  ///
  /// The width and resolution have to match, and three moves have limits:
  ///
  /// - the centre, on each axis across the light: `DRIFT`
  /// - the end of the longest shadow, as the sun turns from the map's light: `TURN_TEXELS`
  /// - each end of the level's span along the light: the `DEPTH_STEP` margin of `fit`, less the move from the turn
  ///
  /// The map is sampled with the matrix it was drawn with, so within these limits its depth holds every caster and
  /// receiver of the span.
  pub(crate) fn is_held_by(&self, drawn: &Self) -> bool {
    self.is_held_within(drawn, 1.0)
  }

  /// Returns whether a map drawn at `drawn` is within `share` of the limits of `is_held_by`, so its successor can be
  /// drawn before it runs out.
  pub(crate) fn is_held_within(&self, drawn: &Self, share: f32) -> bool {
    self.get_strayed(drawn) <= share
  }

  /// Returns the move of this fit from `drawn` as a share of the limits of `is_held_by`: above one past them, and
  /// infinite when the map can never serve this fit.
  pub(crate) fn get_strayed(&self, drawn: &Self) -> f32 {
    let [x, y, _, width, resolution, nearest, farthest, light @ ..] = self.key;
    let [
      drawn_x,
      drawn_y,
      drawn_z,
      drawn_width,
      drawn_resolution,
      drawn_nearest,
      drawn_farthest,
      drawn_light @ ..,
    ] = drawn.key;
    let facing: f32 = Vec3::from(light).dot(Vec3::from(drawn_light));

    // The key of a map never drawn is NaN, which compares neither equal nor facing.
    if width != drawn_width || resolution != drawn_resolution || facing.is_nan() || facing <= 0.0 {
      return f32::INFINITY;
    }

    // The sine of the turn, as the cosine rounds to one for a turn this small.
    let turn: f32 = Vec3::from(light).cross(Vec3::from(drawn_light)).length();
    // Start and end of the drawn map's depth along its light.
    let drawn_from: f32 = drawn_z - drawn.back;
    let drawn_to: f32 = drawn_from + drawn.far;
    // The most that the turn alone moves a point of the drawn map along the light: its distance across the light times
    // the sine, plus its distance along it times one less the cosine.
    let moved: f32 = (drawn_x.hypot(drawn_y) + width) * turn + drawn_from.abs().max(drawn_to.abs()) * (1.0 - facing);
    // `fit` adds a step past each end of the level's span, so an end that moved by less, the turn included, is still in
    // the map.
    let span_slack: f32 = width * DEPTH_STEP - moved;
    let span_moved: f32 = (nearest - drawn_nearest).abs().max((farthest - drawn_farthest).abs());
    let span: f32 = match (span_moved > 0.0, span_slack > 0.0) {
      (false, _) => 0.0,
      (true, true) => span_moved / span_slack,
      (true, false) => f32::INFINITY,
    };
    let across: f32 = (x - drawn_x).abs().max((y - drawn_y).abs()) / (width * DRIFT);

    across.max(span).max(self.get_turned(drawn, turn))
  }

  /// Returns the share of the turn the map drawn at `drawn` holds through that the sun has made, past one once the sun
  /// stands too far from the map's light. `turn` is the angle between the lights the two are drawn for.
  fn get_turned(&self, drawn: &Self, turn: f32) -> f32 {
    let most: f32 = Self::get_turn_most(self.texel, self.shadow_length);
    let drawn_light: Vec3 = Vec3::from_slice(&drawn.key[7..]);
    let strayed: f32 = self.sun.cross(drawn_light).length() / most;

    if strayed > 1.0 {
      return strayed;
    }

    // Fits that lead the sun alike turn by as much as it does, from as far behind the map's light to as far past it.
    turn / (most + drawn.sun.cross(drawn_light).length())
  }

  /// Returns the camera for drawing the rows `first` to `last` (exclusive) of a map `resolution` texels a side.
  ///
  /// Its projection covers only those rows, so their texels match those of the whole map.
  pub(crate) fn get_rows_view(&self, (first, last): (u32, u32), resolution: u32) -> CameraView {
    let width: f32 = self.key[3];
    let half: f32 = width / 2.0;
    let texel: f32 = width / resolution.max(1) as f32;

    CameraView {
      projection: glam::camera::rh::proj::directx::orthographic(
        -half,
        half,
        half - last as f32 * texel,
        half - first as f32 * texel,
        self.far,
        0.0,
      ),
      ..self.view
    }
  }
}
