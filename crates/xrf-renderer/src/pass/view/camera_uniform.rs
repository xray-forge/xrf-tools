use xrf_math::glam::{Mat4, UVec4, Vec3, Vec4};
use xrf_renderer_contract::{
  CameraView, RenderDebugView, RenderParallaxSettings, RenderRect, RenderSurfaceColor, RenderTerrainSettings,
  RenderViewOptions,
};
use xrf_renderer_core::ShaderStruct;

use crate::pass::view::first_person_lens::FirstPersonLens;
use crate::pass::view::light_view::LightView;
use crate::pass::view::view_motion::ViewMotion;
use crate::scene::static_scene::draw::static_selection::StaticSelection;

/// Camera and frame switches of a viewport, WGSL's `Camera` bound by `shaders/common/camera.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Camera")]
pub(crate) struct CameraUniform {
  pub view_projection: Mat4,
  pub inverse_view_projection: Mat4,
  pub view: Mat4,
  pub projection: Mat4,
  pub inverse_projection: Mat4,
  /// Eye position in renderer space.
  pub position: Vec4,
  /// Viewport size in device pixels, then its top left corner in the window.
  pub viewport: Vec4,
  /// Frustum planes in renderer space, pointing inward.
  pub planes: [Vec4; 6],
  /// Textured, bumped, the baked hemisphere's strength, and the surface bits:
  /// - 1: the engines' steep parallax;
  /// - 2, 4, 8: the parallax, bump and height debug views in place of the albedo;
  /// - 16: parallax occlusion;
  /// - 32: the sampled mip debug view;
  /// - 64: hex tiled terrain details.
  pub switches: Vec4,
  /// 1 for wireframe static surfaces, the repeats of a UV checker in place of every texture (zero for none), 1 where
  /// surfaces draw solid with alpha ignored, and 1 where an untextured surface is clay rather than its shader's tint.
  pub modes: Vec4,
  /// World to clip without the jitter, for this frame and the last, which measure a surface's motion.
  pub motion_current: Mat4,
  pub motion_previous: Mat4,
  /// World to clip with the last frame's jitter, for reprojecting into its targets.
  pub view_projection_previous: Mat4,
  /// View matrix of the last frame, which gives a first-person place its motion.
  pub view_previous: Mat4,
  /// First-person lens (`camera_first_person_world`): magnification over the camera's own, the share of the depth range
  /// nearest the eye, the near plane in metres, and 1 where the view draws first-person places.
  pub first_person: Vec4,
  /// Colour shown where nothing is drawn, not even sky or fog; `w` is 1 where it is set.
  pub backdrop: Vec4,
  /// Colour of a surface with no base texture; `w` is 1 where it is set, and the surface is white where it is not.
  pub plain: Vec4,
  /// Second colour of a checkerboard backdrop, then its square's side in render pixels; zero for a plain backdrop.
  pub backdrop_checkerboard: Vec4,
  /// 1 while something is selected, the place its clusters are drawn in or `u32::MAX` for any, and the number of runs.
  pub selection: UVec4,
  /// Selected cluster runs, two per row, each as its first cluster and the one past its last.
  pub selection_runs: [UVec4; SELECTION_ROWS],
  /// Parallax settings over four vectors:
  /// - `parallax`: the most steps, the range in metres, the depth in detail coordinates, and 1 for a refined march;
  /// - `parallax_light`: the sun's direction in view space, and how much sunlight the relief blocks in its hollows;
  /// - `parallax_mix`: the height blend of terrain layers, and the darkening of low ground;
  /// - `parallax_surface`: a level surface's depth and range, and the share of its depth its heights are smoothed over.
  pub parallax: Vec4,
  pub parallax_light: Vec4,
  pub parallax_mix: Vec4,
  pub parallax_surface: Vec4,
  /// Hex tiling of the terrain (`RenderTerrainSettings`), read where `switches.w` enables it: the hexagons' scale, the
  /// rotation of a copy, and the sharpness where copies meet.
  pub terrain: Vec4,
  /// Output switches:
  /// - `x`: 1 where the scene holds linear light that the window pass tonemaps, 0 where passes write tonemapped colour
  ///   as the engine does;
  /// - `y`: mip bias of surface textures, negative sharper, zero for any camera but a viewport's own;
  /// - `z`: debug view the sun and the lamps draw (`LightView`), 0 for their light;
  /// - `w`: 0 for the engine's light, 1 for linear light with the engine's lamp falloff, 2 for linear light with the
  ///   windowed inverse square falloff.
  pub output: Vec4,
}

/// Rows of selection runs, two runs each.
const SELECTION_ROWS: usize = 32;

impl CameraUniform {
  /// Returns the `switches` of a viewport's own camera for its `options`.
  pub(crate) fn get_switches(options: &RenderViewOptions) -> Vec4 {
    Vec4::new(
      f32::from(u8::from(options.mode.surface_color == RenderSurfaceColor::Textured)),
      u32::from(options.mode.is_normal_mapped) as f32,
      options.features.hemi_strength,
      f32::from(
        u8::from(options.features.parallax.is_steep)
          | (u8::from(options.mode.debug_view == RenderDebugView::Parallax) << 1)
          | (u8::from(options.mode.debug_view == RenderDebugView::NormalMaps) << 2)
          | (u8::from(options.mode.debug_view == RenderDebugView::HeightMaps) << 3)
          | (u8::from(options.features.parallax.is_occlusion()) << 4)
          | (u8::from(options.mode.debug_view == RenderDebugView::SampledMip) << 5)
          | (u8::from(options.features.terrain.is_hex_tiled()) << 6),
      ),
    )
  }

  pub(crate) fn new(view: &CameraView, rect: RenderRect, switches: Vec4) -> Self {
    let view_projection: Mat4 = view.get_view_projection();

    Self {
      view_projection,
      inverse_view_projection: view_projection.inverse(),
      view: view.view,
      projection: view.projection,
      inverse_projection: view.projection.inverse(),
      position: view.position.extend(1.0),
      viewport: Vec4::new(rect.width as f32, rect.height as f32, rect.x as f32, rect.y as f32),
      planes: view.get_planes(),
      switches,
      modes: Vec4::ZERO,
      motion_current: view_projection,
      motion_previous: view_projection,
      view_projection_previous: view_projection,
      view_previous: view.view,
      first_person: Vec4::ZERO,
      backdrop: Vec4::ZERO,
      plain: Vec4::ZERO,
      backdrop_checkerboard: Vec4::ZERO,
      selection: UVec4::ZERO,
      selection_runs: [UVec4::ZERO; SELECTION_ROWS],
      parallax: Vec4::ZERO,
      parallax_light: Vec4::ZERO,
      parallax_mix: Vec4::ZERO,
      parallax_surface: Vec4::ZERO,
      terrain: Vec4::ZERO,
      output: Vec4::ZERO,
    }
  }

  /// Sets the terrain's hex tiling.
  pub(crate) fn with_terrain(mut self, settings: &RenderTerrainSettings) -> Self {
    self.terrain = Vec4::new(settings.scale, settings.rotation, settings.sharpness, 0.0);
    self
  }

  /// Sets the parallax, with relief shadows towards `to_sun`, a view space direction.
  pub(crate) fn with_parallax(mut self, settings: &RenderParallaxSettings, to_sun: Vec3) -> Self {
    self.parallax = Vec4::new(
      settings.steps as f32,
      settings.range,
      settings.height,
      f32::from(u8::from(settings.is_refined)),
    );
    self.parallax_light = to_sun.normalize_or_zero().extend(settings.shadow);
    self.parallax_mix = Vec4::new(settings.blending, settings.cavity, 0.0, 0.0);
    self.parallax_surface = Vec4::new(
      settings.surface_height,
      settings.surface_range,
      settings.surface_smoothing,
      0.0,
    );
    self
  }

  /// Sets the options of an asset viewer: the UV checker, solid surfaces where alpha is hidden, the backdrop, and the
  /// colour of untextured surfaces. `scale` is render pixels per viewport pixel, for the size of a backdrop square.
  pub(crate) fn with_asset_view(mut self, options: &RenderViewOptions, scale: f32) -> Self {
    let to_set = |color: Option<[f32; 3]>| color.map_or(Vec4::ZERO, |it| Vec4::from((Vec3::from(it), 1.0)));

    self.modes.y = options.asset.checker;
    self.modes.z = f32::from(u8::from(!options.show.is_alpha_visible));
    self.backdrop = to_set(options.asset.backdrop);
    self.plain = to_set(options.asset.plain_color);
    self.backdrop_checkerboard = options
      .asset
      .backdrop_checkerboard
      .map_or(Vec4::ZERO, |it| Vec3::from(it.color).extend((it.size * scale).max(1.0)));
    self
  }

  /// Sets the matrices that measure motion and reproject into the last frame.
  pub(crate) fn with_motion(mut self, motion: ViewMotion) -> Self {
    self.motion_current = motion.current;
    self.motion_previous = motion.previous;
    self.view_projection_previous = motion.jittered_previous;
    self.view_previous = motion.view_previous;
    self
  }

  /// Sets the lens of first-person places, which are left out without one.
  pub(crate) fn with_first_person(mut self, lens: Option<FirstPersonLens>) -> Self {
    self.first_person = lens.map_or(Vec4::ZERO, FirstPersonLens::to_uniform);
    self
  }

  /// Sets the selection the G-buffer marks. Runs past the limit are joined with their nearest neighbours, which marks
  /// the fewest clusters outside the selection.
  pub(crate) fn with_selection(mut self, selection: Option<&StaticSelection>) -> Self {
    let Some(selection) = selection.filter(|it| !it.runs.is_empty()) else {
      return self;
    };
    let runs: Vec<[u32; 2]> = Self::join_nearest(&selection.runs, SELECTION_ROWS * 2);

    self.selection = UVec4::new(1, selection.place.unwrap_or(u32::MAX), runs.len() as u32, 0);

    for (index, run) in runs.iter().enumerate() {
      self.selection_runs[index / 2][(index % 2) * 2] = run[0];
      self.selection_runs[index / 2][(index % 2) * 2 + 1] = run[1];
    }

    self
  }

  /// Sets whether an untextured surface draws as clay or as its shader's tint.
  pub(crate) fn with_surface_color(mut self, color: RenderSurfaceColor) -> Self {
    self.modes.w = f32::from(u8::from(color == RenderSurfaceColor::Clay));
    self
  }

  /// Sets the mip bias of surface textures, negative sharper, so a temporal resolve can recover detail in a frame drawn
  /// below its output size.
  pub(crate) fn with_texture_bias(mut self, bias: f32) -> Self {
    self.output.y = bias;
    self
  }

  /// Sets what the sun and the lamps draw: their light, or what a debug `view` shows in its place.
  pub(crate) fn with_light_view(mut self, view: RenderDebugView) -> Self {
    self.output.z = LightView::of(view) as u32 as f32;
    self
  }

  /// Sets the light model from the view's options: the engine's, or linear light with the engine's lamp falloff or the
  /// windowed inverse square (`RenderViewOptions::is_falloff_inverse_square`).
  pub(crate) fn with_physical_light(mut self, options: &RenderViewOptions) -> Self {
    self.output.w = if !options.is_light_linear() {
      0.0
    } else if options.is_falloff_inverse_square() {
      2.0
    } else {
      1.0
    };
    self
  }

  /// Sets whether the scene holds linear light or tonemapped colour.
  pub(crate) fn with_linear_scene(mut self, is_linear: bool) -> Self {
    self.output.x = f32::from(u8::from(is_linear));
    self
  }

  /// Sets whether static surfaces draw as wireframe.
  pub(crate) fn with_wireframe(mut self, is_wireframe: bool) -> Self {
    self.modes.x = f32::from(u8::from(is_wireframe));
    self
  }

  /// Joins sorted runs across their narrowest gaps, the earlier first among equals, until at most `most` remain.
  fn join_nearest(runs: &[[u32; 2]], most: usize) -> Vec<[u32; 2]> {
    if runs.len() <= most {
      return runs.to_vec();
    }

    // A join leaves every other gap unchanged, so only the widest gaps still split the runs.
    let mut gaps: Vec<(u32, usize)> = (1..runs.len())
      .map(|index| (runs[index][0].saturating_sub(runs[index - 1][1]), index))
      .collect();

    gaps.sort_unstable();

    let mut parts: Vec<usize> = gaps[runs.len() - most.max(1)..]
      .iter()
      .map(|(_, index)| *index)
      .collect();

    parts.sort_unstable();

    let mut start: usize = 0;

    parts
      .into_iter()
      .chain([runs.len()])
      .map(|part| {
        let run: [u32; 2] = [runs[start][0], runs[part - 1][1]];

        start = part;
        run
      })
      .collect()
  }
}
