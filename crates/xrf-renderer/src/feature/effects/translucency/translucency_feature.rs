mod translucency_feature_glass;

use xrf_math::glam::Mat4;
use xrf_renderer_contract::{CameraFrustum, CameraView, StaticLayout};
use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment, GraphTexture,
  GraphTextureDescriptor, RasterPassBuilder, StorageArray,
};

use crate::feature::effects::over_scene::add_over_scene;
use crate::feature::effects::translucency::glass::glass_uniform::GlassUniform;
use crate::feature::effects::translucency::sorted_run::SortedRun;
use crate::feature::effects::translucency::translucent_draw::TranslucentDraw;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::jitter_guard::JitterGuard;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::texture_copy::add_texture_rects_copy;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::level_passes::LevelPasses;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::item::static_sorted_place::StaticSortedPlace;
use crate::scene::static_scene::surface::static_surface_pass::StaticSurfacePass;

/// Translucent surfaces of the static scene over the lit scene: the blended, added and multiplied ones in the cull's
/// order, the strictly sorted ones back to front, the refractive glass, the distorting surfaces' special pass, and the
/// selected ones' mark.
#[derive(Default)]
pub(crate) struct TranslucencyFeature {
  /// Sorted clusters in view, back to front, as `(cluster, place)` entries, and their runs.
  sorted: Option<wgpu::Buffer>,
  sorted_count: u32,
  sorted_runs: Vec<SortedRun>,
  /// Uniform of the refractive glass, where it draws.
  glass: Option<GlassUniform>,
  /// Screen tiles the visible distorting surfaces of a lit view may touch, by their bounding spheres.
  distortion_tiles: ScreenTiles,
  /// Screen tiles the translucent surfaces of a linear scene may touch, whose blends read the scene behind them.
  blended_tiles: ScreenTiles,
}

impl TranslucencyFeature {
  /// Prepares this frame's translucent surfaces of the `scene` in `sight`: writes their sorted list through `encoder`,
  /// and decides whether the refractive glass draws and which tiles the distorting and the blended surfaces may touch.
  pub(crate) fn prepare(
    &mut self,
    &ViewPrepare {
      device, view, options, ..
    }: &ViewPrepare<'_>,
    scene: &LevelScene,
    encoder: &mut FrameEncoder,
    sight: &StaticSight,
  ) {
    self.prepare_sorted(scene, device, encoder, view);
    self.distortion_tiles = ScreenTiles::default();
    self.blended_tiles = ScreenTiles::default();

    if options.mode.is_lit && !options.mode.is_wireframe && sight.has_pass(StaticSurfacePass::Distortion) {
      self.distortion_tiles = Self::cover_seen(scene, view, |sight| sight.has_pass(StaticSurfacePass::Distortion));
    }

    if options.is_scene_linear() && sight.is_translucent() {
      self.blended_tiles = Self::cover_seen(scene, view, StaticSight::is_translucent);
    }

    self.glass = (options.features.glass.is_refractive()
      && options.mode.is_lit
      && !options.mode.is_wireframe
      && sight.has_pass(StaticSurfacePass::Glass))
    .then_some(GlassUniform {
      refraction: options.features.glass.refraction,
    });
  }

  /// Returns the screen tiles touched by the bounding spheres in view whose sight `is_wanted` accepts.
  fn cover_seen(scene: &LevelScene, view: &CameraView, is_wanted: impl Fn(StaticSight) -> bool) -> ScreenTiles {
    let (frustum, view_projection): (CameraFrustum, Mat4) = (view.get_frustum(), view.get_view_projection());
    let mut tiles: ScreenTiles = ScreenTiles::default();

    for sphere in scene.statics.list_seen_spheres(&frustum, is_wanted) {
      tiles.cover_sphere(view_projection, sphere);
    }

    tiles
  }

  /// Lists the sorted translucent clusters in view, the models' and the level's strictly sorted ones, and binds the
  /// list for the sorted pass.
  ///
  /// Places go back to front by distance, each place's clusters in their parts' order, as the engine draws its sorted
  /// blended objects. Neighbours with one layout form a run, drawn with that layout's program.
  fn prepare_sorted(
    &mut self,
    scene: &LevelScene,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    view: &CameraView,
  ) {
    let frustum: CameraFrustum = view.get_frustum();
    let mut places: Vec<(f32, StaticSortedPlace<'_>)> = scene
      .statics
      .list_sorted_places()
      .filter(|place| frustum.reaches(place.sphere))
      .map(|place| (place.get_distance(view.position), place))
      .collect();

    places.sort_by(|a, b| b.0.total_cmp(&a.0));

    let mut entries: Vec<[u32; 2]> = Vec::new();
    let mut runs: Vec<SortedRun> = Vec::new();

    for (_, place) in &places {
      let first: u32 = entries.len() as u32;

      entries.extend(
        place
          .clusters
          .iter()
          .flat_map(|run| (run.first..run.first + run.count).map(|cluster| [cluster, place.place])),
      );

      let count: u32 = entries.len() as u32 - first;

      match runs.last_mut() {
        Some(run) if run.layout == place.layout => run.count += count,
        _ => runs.push(SortedRun {
          layout: place.layout,
          first,
          count,
        }),
      }
    }

    let bytes: &[u8] = bytemuck::cast_slice(&entries);

    self.sorted_count = entries.len() as u32;
    self.sorted_runs = runs;

    if bytes.is_empty() {
      return;
    }

    if self
      .sorted
      .as_ref()
      .is_none_or(|buffer| buffer.size() < bytes.len() as u64)
    {
      self.sorted = Some(device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sorted translucency"),
        size: (bytes.len() as u64).next_power_of_two(),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      }));
    }

    let Some(buffer) = &self.sorted else {
      return;
    };

    encoder.write_buffer(buffer, 0, bytes);
  }

  /// Returns the screen tiles a visible distorting surface may touch, in a lit and solid view.
  pub(crate) fn get_distortion_tiles(&self) -> &ScreenTiles {
    &self.distortion_tiles
  }

  /// Copies the lit scene for the translucent surfaces to blend with, only in the tiles they may touch, and returns the
  /// copy, or a placeholder when none blends with it.
  pub(crate) fn add_scene_behind(&self, graph: &mut FrameGraph<'_>, handles: ViewTargetHandles) -> GraphTexture {
    if self.blended_tiles.is_empty() {
      return handles.nothing;
    }

    let (width, height) = handles.size;
    let copy: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "scene behind translucency",
      width,
      height,
      ViewTargets::SCENE,
    ));

    add_texture_rects_copy(
      graph,
      "scene behind translucency",
      handles.scene,
      copy,
      self.blended_tiles.get_rects(handles.size),
    );

    copy
  }

  /// Adds the blended, added and multiplied surfaces over the lit scene, in the cull's order.
  pub(crate) fn add_passes<'a>(
    &self,
    graph: &mut FrameGraph<'a>,
    passes: LevelPasses<'a>,
    draw: &TranslucentDraw<'a>,
    sky: SkyParameters<'a>,
  ) {
    let TranslucentDraw {
      view,
      textures,
      handles,
      layouts,
      args,
      translucency,
      ..
    } = *draw;

    args
      .declare(StaticDraws::declare_layouts(
        add_over_scene(graph, handles, "translucency"),
        &layouts,
      ))
      .parameters(&translucency)
      .parameters(&sky)
      .record(move |context| {
        let args: Vec<&wgpu::Buffer> = args.resolve(context);

        passes.effects.translucency.record(
          context,
          StaticLayoutBindings::new(view, &layouts, textures),
          &translucency,
          &sky,
          &args,
        );
      });
  }

  /// Adds the sorted surfaces back to front after the particles, as the engine draws `mapSorted` after its unsorted
  /// forward passes. Adds nothing where none is in view.
  pub(crate) fn add_sorted<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    draw: &TranslucentDraw<'a>,
    sky: SkyParameters<'a>,
  ) {
    let TranslucentDraw {
      view,
      textures,
      handles,
      statics,
      translucency,
      ..
    } = *draw;
    let Some(list) = self.sorted.as_ref().filter(|_| self.sorted_count > 0) else {
      return;
    };
    let list: GraphBuffer = bindings.import_buffer(&mut *graph, "sorted translucency", list);
    let sorted: [StaticDrawParameters; StaticLayout::COUNT] = statics.get_layout_draws(StorageArray::new(list));
    let runs: &'a [SortedRun] = &self.sorted_runs;

    StaticDraws::declare_layouts(add_over_scene(graph, handles, "sorted translucency"), &sorted)
      .parameters(&translucency)
      .parameters(&sky)
      .record(move |context| {
        passes.effects.translucency.record_sorted(
          context,
          StaticLayoutBindings::new(view, &sorted, textures),
          &translucency,
          &sky,
          runs,
        );
      });
  }

  /// Adds the distorting surfaces' special pass, such as window glass that bends its background, into the distortion
  /// target after the water and the particles, as the engine draws `mapDistort` after every forward pass. Adds nothing
  /// where none touches the frame.
  pub(crate) fn add_distortion<'a>(
    &self,
    graph: &mut FrameGraph<'a>,
    passes: LevelPasses<'a>,
    draw: &TranslucentDraw<'a>,
    sky: SkyParameters<'a>,
  ) {
    let TranslucentDraw {
      view,
      textures,
      handles,
      layouts,
      args,
      translucency,
      ..
    } = *draw;

    if self.distortion_tiles.is_empty() {
      return;
    }

    let pass: RasterPassBuilder<'_, 'a> = graph
      .add_raster_pass("translucency distortion")
      .color(GraphColorAttachment::new(handles.distortion, wgpu::LoadOp::Load))
      .depth(GraphDepthAttachment::new_read_only(handles.depth));

    args
      .declare(StaticDraws::declare_layouts(pass, &layouts))
      .parameters(&translucency)
      .parameters(&sky)
      .record(move |context| {
        let args: Vec<&wgpu::Buffer> = args.resolve(context);

        passes.effects.translucency.record_distortion(
          context,
          StaticLayoutBindings::new(view, &layouts, textures),
          &translucency,
          &sky,
          &args,
        );
      });
  }

  /// Adds the selected surfaces' mark into the material target, by which the present outlines the selection.
  pub(crate) fn add_selection_passes<'a>(
    &self,
    graph: &mut FrameGraph<'a>,
    passes: LevelPasses<'a>,
    draw: &TranslucentDraw<'a>,
  ) {
    let TranslucentDraw {
      view,
      textures,
      handles,
      layouts,
      args,
      ..
    } = *draw;
    // Marks the selected glass for the present's outline: an editor overlay, not light.
    let pass: RasterPassBuilder<'_, 'a> = graph
      .add_raster_pass("translucency selection")
      .tag(JitterGuard::READS_DEPTH)
      .tag(JitterGuard::READS_MATERIAL)
      .color(GraphColorAttachment::new(handles.material, wgpu::LoadOp::Load))
      .depth(GraphDepthAttachment::new_read_only(handles.depth));

    args
      .declare(StaticDraws::declare_layouts(pass, &layouts))
      .record(move |context| {
        let args: Vec<&wgpu::Buffer> = args.resolve(context);

        passes.effects.translucency.record_selection(
          context,
          StaticLayoutBindings::new(view, &layouts, textures),
          &args,
        );
      });
  }
}

impl ViewFeature for TranslucencyFeature {}
