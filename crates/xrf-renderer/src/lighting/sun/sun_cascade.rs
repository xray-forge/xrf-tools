use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::CameraView;

use crate::lighting::sun::sun_cascade_basis::SunCascadeBasis;
use crate::lighting::sun::sun_cascade_placement::SunCascadePlacement;
use crate::lighting::sun::sun_view_rays::SunViewRays;
use crate::scene::static_scene::static_depth_range::StaticDepthRange;

/// How far a cascade's map reaches below its centre at least, in widths: the engine's `1.41421 * map_size`.
const DEPTH: f32 = std::f32::consts::SQRT_2;

/// The step, in widths, a cascade's place along the light is rounded to, so a move along it alone keeps the map.
const DEPTH_STEP: f32 = 1.0 / 16.0;

/// How far, in widths, a cascade may stray from where its map was drawn and still wait for its stagger to draw it.
const DRIFT: f32 = 1.0 / 16.0;

/// Texels a caster as far towards the sun as the map reaches may see its shadow move as the sun turns before a map
/// stops holding: a clock running turns the light a little every frame, which alone would draw every cascade every
/// frame.
const TURN_TEXELS: f32 = 0.5;

/// One cascade of the sun's shadow: a square of the level seen from the sun, placed every frame as the engine places it
/// (`compute_caster_model_fixed`), then snapped to the map's own texels, so moving the camera slides the map a whole
/// texel at a time and its edges do not shimmer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SunCascade {
  /// What the cascade is drawn from: looking along the light, the square's width across, depth reversed.
  pub view: CameraView,
  /// Metres one texel of its map is across.
  pub texel: f32,
  /// Bumped whenever the map moved, so its casters are culled and drawn again.
  pub version: u64,
  /// How far towards the sun from its square's centre its map reaches, which its farthest caster stands within.
  back: f32,
  /// How far down the light its map reaches, from where it is seen.
  far: f32,
  /// What it was last fitted by: its square's place, width, resolution, the level's span along the light and the light.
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
      far: 0.0,
      key: [f32::NAN; 10],
    }
  }
}

impl SunCascade {
  /// Fits the cascade to the camera, starting where the view's edges left the cascade before it, and carries them on;
  /// through parallel rays, a level map's, centred on the box the view holds, which a width of its diagonal covers
  /// whichever way the light comes.
  ///
  /// `direction` is where the sun's light travels; `width` and `resolution` are the map's metres and texels across;
  /// `range` is how far along the light the level stands, nearest and farthest, which its casters and receivers stand
  /// within: measured from the level rather than the camera, a caster's shadow does not come and go as the camera moves
  /// along the light.
  pub(crate) fn fit(
    &mut self,
    camera: &CameraView,
    rays: &mut SunViewRays,
    direction: Vec3,
    width: f32,
    resolution: u32,
    range: StaticDepthRange,
  ) {
    let basis: SunCascadeBasis = SunCascadeBasis::new(direction);
    let look: Vec3 = -camera.view.inverse().z_axis.truncate().normalize_or_zero();
    // The engine's light stands over the camera: the square starts centred on it, and is then moved across the light.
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
    let StaticDepthRange { nearest, farthest } = range;
    // A step further each way than the rounding strays, towards the sun as far as the level stands and below the centre
    // to its far side, the engine's margin at least: a camera flying high still has its ground in the map.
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
    self.far = far;
    self.view = CameraView {
      position: eye,
      view: glam::camera::rh::view::look_at_mat4(eye, snapped, basis.up),
      // Near and far swapped reverse the depth, as the camera's own is.
      projection: glam::camera::rh::proj::directx::orthographic(-half, half, -half, half, far, 0.0),
    };
  }

  /// Whether a map drawn at `drawn` still holds this fit near enough to wait for its turn to be redrawn.
  ///
  /// It holds at the same width and resolution, within `DRIFT` of the drawn centre on each axis across the light, under
  /// a light turned by less than moves a caster `TURN_TEXELS` texels, and with each end of the level's span along the
  /// light moved by less than the `DEPTH_STEP` that `fit` keeps past it, less the turn's own move. The map is sampled
  /// with the matrix it was drawn with, so this keeps every caster and receiver the span names within its depth,
  /// wherever along the light the centre went.
  pub(crate) fn is_held_by(&self, drawn: &Self) -> bool {
    self.is_held_within(drawn, 1.0)
  }

  /// Whether a map drawn at `drawn` holds this fit at the same snapped place, the light alone turned within what
  /// `is_held_by` allows: the nearest cascade, seen closest, keeps its texels where they were while the sun turns.
  pub(crate) fn is_held_in_place_by(&self, drawn: &Self) -> bool {
    self.get_place() == drawn.get_place() && self.is_held_by(drawn)
  }

  /// Where its square's centre was snapped to: across the light by its texels, along it by its depth step.
  fn get_place(&self) -> [f32; 3] {
    let [x, y, z, ..] = self.key;

    [x, y, z]
  }

  /// Whether a map drawn at `drawn` holds this fit within `share` of what `is_held_by` allows: a map about to stop
  /// holding has its successor drawn ahead.
  pub(crate) fn is_held_within(&self, drawn: &Self, share: f32) -> bool {
    self.get_strayed(drawn) <= share
  }

  /// How far this fit strayed from `drawn`, as the share of what a map drawn there holds: past one where it no longer
  /// does (`is_held_by`), without end where it never would.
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

    // A map never drawn compares as no number, which is neither equal nor facing.
    if width != drawn_width || resolution != drawn_resolution || facing.is_nan() || facing <= 0.0 {
      return f32::INFINITY;
    }

    // The turn's sine, as a cosine this near one rounds to it.
    let turn: f32 = Vec3::from(light).cross(Vec3::from(drawn_light)).length();
    // Where along its light the drawn map's depth starts and ends.
    let drawn_from: f32 = drawn_z - drawn.back;
    let drawn_to: f32 = drawn_from + drawn.far;
    // How far the turn alone moves a point of the drawn map along the light: its reach across the light times the
    // turn's sine, plus its reach along it times one less the cosine.
    let moved: f32 = (drawn_x.hypot(drawn_y) + width) * turn + drawn_from.abs().max(drawn_to.abs()) * (1.0 - facing);
    // `fit` draws a step past each end of the level's span, so an end that moved by less, the turn's move counted, is
    // still within the map.
    let span_slack: f32 = width * DEPTH_STEP - moved;
    let span_moved: f32 = (nearest - drawn_nearest).abs().max((farthest - drawn_farthest).abs());
    let span: f32 = match (span_moved > 0.0, span_slack > 0.0) {
      (false, _) => 0.0,
      (true, true) => span_moved / span_slack,
      (true, false) => f32::INFINITY,
    };
    let across: f32 = (x - drawn_x).abs().max((y - drawn_y).abs()) / (width * DRIFT);

    across
      .max(span)
      .max(turn * self.back.max(1.0) / (TURN_TEXELS * self.texel))
  }

  /// The camera rows `first` to `last` (past the end) of its map `resolution` texels across are drawn by: its own, its
  /// projection narrowed to those rows, so their texels land where the whole map's would.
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
