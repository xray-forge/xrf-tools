use xrf_math::glam::{Mat4, UVec4, Vec3, Vec4};
use xrf_renderer_core::ShaderStruct;

use crate::camera::camera_view::CameraView;
use crate::contract::feature::scene::render_parallax_settings::RenderParallaxSettings;
use crate::contract::feature::scene::render_terrain_settings::RenderTerrainSettings;
use crate::contract::view::output::render_debug_view::RenderDebugView;
use crate::contract::view::render_surface_color::RenderSurfaceColor;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::contract::viewport::render_rect::RenderRect;
use crate::pass::view::light_view::LightView;
use crate::pass::view::view_motion::ViewMotion;
use crate::scene::static_scene::draw::static_selection::StaticSelection;

/// What every pass drawing a viewport knows of its camera and the frame's switches: WGSL's `Camera`, which
/// `shaders/common/camera.wgsl` binds.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Camera")]
pub(crate) struct CameraUniform {
  pub view_projection: Mat4,
  pub inverse_view_projection: Mat4,
  pub view: Mat4,
  pub projection: Mat4,
  pub inverse_projection: Mat4,
  /// The eye in renderer space.
  pub position: Vec4,
  /// The viewport's size in device pixels, then its top left corner in the window.
  pub viewport: Vec4,
  /// The frustum's planes in renderer space, pointing inward.
  pub planes: [Vec4; 6],
  /// Textured, bumped, the baked hemisphere's strength, and the surfaces' bits: one where the engines' steep parallax
  /// is drawn, two, four and eight where the G-buffer draws the parallax, the bumps or the heights in place of the
  /// albedo for their debug views, sixteen where the parallax occlusion is marched, thirty two where it draws the
  /// sampled mip.
  pub switches: Vec4,
  /// One where the static surfaces draw as their triangles' edges; times a uv checker repeats in place of every
  /// surface's textures, zero for none; one where surfaces draw solid, their alpha ignored; one where an untextured
  /// surface is clay rather than its shader's tint.
  pub modes: Vec4,
  /// World to clip without the jitter, this frame and the last, which a surface's motion is measured by.
  pub motion_current: Mat4,
  pub motion_previous: Mat4,
  /// World to clip with the jitter the last frame drew by, which a read of that frame's targets reprojects through.
  pub view_projection_previous: Mat4,
  /// The last frame's view, which a first-person place stood in the world by for its motion.
  pub view_previous: Mat4,
  /// The first-person lens a first-person place is drawn through (`camera_first_person_world`): how far it magnifies
  /// over the camera's own, the share of the depth range nearest the eye it draws in, its near plane in metres, and one
  /// where the view draws first-person places at all.
  pub first_person: Vec4,
  /// What shows where nothing was drawn and neither the sky nor the fog is; `w` one where it is set.
  pub backdrop: Vec4,
  /// What a surface naming no base texture is drawn; `w` one where it is set, white where it is not.
  pub plain: Vec4,
  /// The backdrop's second colour, and in `w` the side of a square in render pixels; zero for a plain backdrop.
  pub backdrop_checkerboard: Vec4,
  /// One while something is selected; the place its clusters are drawn in, or `u32::MAX` for any; how many runs follow.
  pub selection: UVec4,
  /// The selection's runs of clusters, two a row: each its first and the one past its last.
  pub selection_runs: [UVec4; SELECTION_ROWS],
  /// The parallax occlusion's steps at most, its range in metres, its depth in detail coordinates, and one where its
  /// march is refined; the sun's direction in view space and how much of it its relief keeps from its hollows; how far
  /// a terrain's layers blend by height, how much its low ground darkens, and a steep surface's depth and range.
  pub parallax: Vec4,
  pub parallax_light: Vec4,
  pub parallax_mix: Vec4,
  /// The terrain's varied tiling (`RenderTerrainSettings`): its hexagons' scale, how far a copy turns, and how sharply
  /// the copies meet; read where `switches.w` varies the terrain.
  pub terrain: Vec4,
  /// One where the scene holds linear light at its exposure, which the window pass tonemaps; zero where every pass
  /// writes tonemapped colour, as the engine's do. Then the mip bias the surfaces' textures are read at, negative
  /// sharper; none for any camera but a viewport's own. Then what the sun and the lamps draw in place of their light
  /// for a debug view (`LightView`): nought their light. Then nought where the light is the engine's, and where it is
  /// computed in linear light, every authored colour decoded (`RenderColorSpace::Linear`), one at the authored levels
  /// and two at the physical ones (`RenderLightLevel`).
  pub output: Vec4,
}

/// Rows of the camera's selection runs, two runs each.
const SELECTION_ROWS: usize = 32;

impl CameraUniform {
  /// The share of the depth range nearest the eye a first-person place draws in, the depth `rmNear`'s viewport gives
  /// hud models.
  const FIRST_PERSON_DEPTH: f32 = 0.02;

  /// The first-person lens's near plane in metres, `R_VIEWPORT_NEAR`, which X-Ray's hud projection is built with.
  const FIRST_PERSON_NEAR: f32 = 0.005;

  /// What a viewport's own camera draws the static scene with by its `options`: textured, bumped, the hemisphere's
  /// strength, then the surfaces' bits (steep, the parallax, bumps and heights debug views, parallax occlusion, the
  /// sampled mip's debug view, the terrain's details hex tiled).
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
      terrain: Vec4::ZERO,
      output: Vec4::ZERO,
    }
  }

  /// The same camera varying the terrain's tiling by `settings`, its scale kept above nought, which the grid divides by.
  pub(crate) fn with_terrain(mut self, settings: &RenderTerrainSettings) -> Self {
    self.terrain = Vec4::new(settings.scale.max(0.25), settings.rotation, settings.sharpness, 0.0);
    self
  }

  /// The same camera marching the parallax occlusion by `settings`, shadowing towards the sun along `to_sun`, a view
  /// space direction.
  pub(crate) fn with_parallax(mut self, settings: &RenderParallaxSettings, to_sun: Vec3) -> Self {
    self.parallax = Vec4::new(
      settings.steps.max(1) as f32,
      settings.range,
      settings.height,
      f32::from(u8::from(settings.is_refined)),
    );
    self.parallax_light = to_sun.normalize_or_zero().extend(settings.shadow);
    self.parallax_mix = Vec4::new(
      settings.blending,
      settings.cavity,
      settings.surface_height,
      settings.surface_range,
    );
    self
  }

  /// The same camera drawing as an asset viewer asks: a uv checker in place of every texture, surfaces solid where
  /// their alpha is not shown, its backdrop and the colour of a surface with no texture. `scale` is render pixels a
  /// viewport pixel, which a backdrop square's side is measured in.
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

  /// The same camera measuring motion between the last frame's unjittered view projection and this one's, and
  /// remembering the jittered one the last frame drew by.
  pub(crate) fn with_motion(mut self, motion: ViewMotion) -> Self {
    self.motion_current = motion.current;
    self.motion_previous = motion.previous;
    self.view_projection_previous = motion.jittered_previous;
    self.view_previous = motion.view_previous;
    self
  }

  /// The same camera drawing first-person places through a lens of `field_of_view` vertical degrees, or leaving them
  /// out without one or where its own lens has parallel rays.
  pub(crate) fn with_first_person(mut self, field_of_view: Option<f32>) -> Self {
    let is_perspective: bool = self.projection.w_axis.w != 1.0;
    let Some(field_of_view) = field_of_view.filter(|it| *it > 0.0 && is_perspective) else {
      self.first_person = Vec4::ZERO;

      return self;
    };
    let focal: f32 = 1.0 / (field_of_view.to_radians() * 0.5).tan();

    self.first_person = Vec4::new(
      focal / self.projection.y_axis.y,
      Self::FIRST_PERSON_DEPTH,
      Self::FIRST_PERSON_NEAR,
      1.0,
    );
    self
  }

  /// The same camera marking what a selection names where the G-buffer draws it; past the runs it holds, the runs
  /// nearest each other are joined, which marks the fewest clusters it does not name.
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

  /// The same camera drawing an untextured surface as clay, or as its shader's tint.
  pub(crate) fn with_surface_color(mut self, color: RenderSurfaceColor) -> Self {
    self.modes.w = f32::from(u8::from(color == RenderSurfaceColor::Clay));
    self
  }

  /// The same camera reading its surfaces' textures `bias` mips away from what their footprint picks, negative
  /// sharper: a temporal resolve gathers the detail a frame drawn smaller than its output would lose.
  pub(crate) fn with_texture_bias(mut self, bias: f32) -> Self {
    self.output.y = bias;
    self
  }

  /// The same camera with the sun and the lamps drawing what `view` shows in place of their light, or their light.
  pub(crate) fn with_light_view(mut self, view: RenderDebugView) -> Self {
    self.output.z = LightView::of(view) as u32 as f32;
    self
  }

  /// The same camera lighting as the view's options ask: as the engine does (nought), or in linear light, its authored
  /// colours decoded, its lamps falling off by the engine's falloff (one) or the windowed inverse square
  /// (`RenderViewOptions::is_falloff_inverse_square`, two).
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

  /// The same camera over a scene holding linear light (`is_linear`), or tonemapped colour.
  pub(crate) fn with_linear_scene(mut self, is_linear: bool) -> Self {
    self.output.x = f32::from(u8::from(is_linear));
    self
  }

  /// The same camera drawing every static surface as its triangles' edges, or as itself.
  pub(crate) fn with_wireframe(mut self, is_wireframe: bool) -> Self {
    self.modes.x = f32::from(u8::from(is_wireframe));
    self
  }

  /// Runs in order joined across their narrowest gaps, the earlier first among equals, until at most `most` remain.
  fn join_nearest(runs: &[[u32; 2]], most: usize) -> Vec<[u32; 2]> {
    if runs.len() <= most {
      return runs.to_vec();
    }

    // A join leaves every other gap as wide as it was, so the runs stay apart only across the gaps joined last.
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
