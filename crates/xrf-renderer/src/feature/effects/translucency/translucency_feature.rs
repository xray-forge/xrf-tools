mod translucency_feature_glass;

use xrf_math::glam::Mat4;
use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment, RasterPassBuilder,
  StorageArray,
};

use crate::camera::camera_frustum::CameraFrustum;
use crate::camera::camera_view::CameraView;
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
use crate::pass::level_passes::LevelPasses;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;
use crate::scene::static_scene::item::static_sorted_place::StaticSortedPlace;
use crate::scene::static_scene::surface::static_surface_pass::StaticSurfacePass;

/// The static scene's translucent surfaces over the lit scene: the blended, added and multiplied ones in the cull's
/// order, the strictly sorted ones back to front, the refractive glass, the distorting surfaces' special pass and the
/// selected ones' mark.
#[derive(Default)]
pub(crate) struct TranslucencyFeature {
  /// The sorted clusters in view, back to front, as `(cluster, place)` entries, and the runs of them.
  sorted: Option<wgpu::Buffer>,
  sorted_count: u32,
  sorted_runs: Vec<SortedRun>,
  /// What the refractive glass draws with, where it draws.
  glass: Option<GlassUniform>,
  /// The tiles of the frame the distorting surfaces in sight of a lit view may touch, by the spheres about them.
  distortion_tiles: ScreenTiles,
}

impl TranslucencyFeature {
  /// Prepares this frame's translucent surfaces of the `scene` in `sight`: writes their sorted list through `encoder`,
  /// and settles whether the refractive glass draws and which tiles a distorting surface may touch.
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

    if options.mode.is_lit && !options.mode.is_wireframe && sight.has_pass(StaticSurfacePass::Distortion) {
      let (frustum, view_projection): (CameraFrustum, Mat4) = (view.get_frustum(), view.get_view_projection());

      for sphere in scene
        .statics
        .list_seen_spheres(&frustum, |sight| sight.has_pass(StaticSurfacePass::Distortion))
      {
        self.distortion_tiles.cover_sphere(view_projection, sphere);
      }
    }

    self.glass = (options.features.glass.is_refractive()
      && options.mode.is_lit
      && !options.mode.is_wireframe
      && sight.has_pass(StaticSurfacePass::Glass))
    .then_some(GlassUniform {
      refraction: options.features.glass.refraction,
    });
  }

  /// Lists the sorted translucent clusters in view, the models' and the level's strictly sorted runs, back to front by
  /// distance and each place's clusters in their parts' order, as the engine draws its sorted blended objects, and the
  /// runs of them alike in layout, which each draw with their layout's program; binds the list for the sorted pass.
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
          .flat_map(|(first, count)| (*first..first + count).map(|cluster| [cluster, place.place])),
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

  /// The tiles of the frame a distorting surface of the scene in sight of a lit, solid view may touch.
  pub(crate) fn get_distortion_tiles(&self) -> &ScreenTiles {
    &self.distortion_tiles
  }

  /// Adds the blended, added and multiplied surfaces in the cull's order, over the lit scene.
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

  /// Adds the sorted surfaces back to front, after the particles, as the engine draws `mapSorted` after its unsorted
  /// forward passes; nothing where none is in view.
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

  /// Adds the distorting surfaces' special pass, a window's glass bending what is behind it, into the distortion target
  /// the water and the particles wrote, as the engine draws `mapDistort` after every forward pass; nothing where none
  /// touches the frame.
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

  /// Adds the selected surfaces' mark into the material target, where the present outlines the selection.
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
    // The selected glass marked for the present's outline: an editor overlay, no light.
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

impl ViewFeature for TranslucencyFeature {
  fn release(&mut self) {
    self.sorted = None;
    self.sorted_count = 0;
    self.sorted_runs.clear();
  }
}
