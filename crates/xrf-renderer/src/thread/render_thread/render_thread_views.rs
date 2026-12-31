use std::borrow::Cow;
use std::sync::Arc;
use std::time::Instant;

use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
use xrf_renderer_contract::{
  CameraFrustum, CameraJumps, CameraView, RenderAssetSource, RenderDebugView, RenderLevelWeather, RenderLighting,
  RenderRect, RenderScale, RenderSceneId, RenderViewFrame, RenderViewOptions,
};
use xrf_renderer_core::FrameEncoder;

use super::RenderThread;
use crate::capture::capture_job::CaptureJob;
use crate::capture::capture_shot::CaptureShot;
use crate::capture::object::object_capture_look::ObjectCaptureLook;
use crate::capture::object::object_shot::ObjectShot;
use crate::capture::sequence::sequence_job::SequenceJob;
use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::frame::time_slicing::time_slice_owner::TimeSliceOwner;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::view_id::ViewId;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::first_person_lens::FirstPersonLens;
use crate::pass::view::view_binding::ViewBinding;
use crate::pass::view::view_motion::ViewMotion;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::page::helpers::view::helper_sources::HelperSources;
use crate::scene::static_scene::draw::static_selection::StaticSelection;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::shader::shader_library::ShaderLibrary;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::running_gpu::RunningGpu;
use crate::thread::views::prepared_view::PreparedView;
use crate::thread::views::readied_view::ReadiedView;
use crate::thread::views::readied_views::ReadiedViews;
use crate::thread::views::scene_recorder::SceneRecorder;
use crate::thread::views::scene_view_framing::SceneViewFraming;
use crate::thread::views::view_work::ViewWork;
use crate::view::record::readied_frame::ReadiedFrame;
use crate::view::scene_view::SceneView;
use crate::view::view_lens::ViewLens;
use crate::view::view_pick::ViewPick;
use crate::viewport::pick::drawn_pick::DrawnPick;
use crate::viewport::pick::pending_pick::PendingPick;
use crate::viewport::pick::pick_unprojection::PickUnprojection;
use crate::viewport::render_viewport::RenderViewport;
use crate::viewport::viewport_parts::ViewportParts;
use crate::window::window_frame::WindowFrame;

/// View drawn this frame, with its viewport's whole rectangle and the scene it draws, if any.
///
/// The rectangle is empty for a capture, whose shots have their own sizes.
struct DrawnView {
  id: ViewId,
  rect: RenderRect,
  scene: Option<RenderSceneId>,
}

impl DrawnView {
  /// Iterates over the views of `drawn` that keep a scene's effects moving when they see them.
  ///
  /// They are the first view, which steps the scene, and every other viewport's own view. Other captures do not count,
  /// since a capture must not change what the windows show, and a map tile sees the whole level.
  fn list_watching(drawn: &[Self], scene: RenderSceneId) -> impl Iterator<Item = &Self> {
    drawn
      .iter()
      .filter(move |view| view.scene == Some(scene))
      .enumerate()
      .filter(|(index, view)| *index == 0 || !view.id.is_capture())
      .map(|(_, view)| view)
  }
}

impl RenderThread {
  /// Readies the frame and pick of each drawn view, in three phases.
  ///
  /// Each view prepares from its scene and returns its requests, each scene settles its views' requests, and each view
  /// then finishes its frame. A scene's driving viewport comes first and steps the scene. Returns the frames and, for
  /// each scene, the first view with a ready frame, which records the scene's own work.
  pub(super) fn ready_views(
    &mut self,
    gpu: &mut GpuState,
    windows: &[WindowFrame],
    encoder: &mut FrameEncoder,
    phases: &mut FramePhases,
  ) -> ReadiedViews {
    // All views share one texture cache, so the renderer's settings decide its filtering, except while an object is
    // captured with its own.
    gpu.textures.set_filterings(
      &gpu.context.device,
      self.settings.texture_filtering,
      self
        .viewports
        .values()
        .flat_map(RenderViewport::list_texture_filterings),
    );

    let drawn: Vec<DrawnView> = self.list_drawn_views(windows);

    gpu
      .textures
      .rebind(&gpu.context.device, !drawn.is_empty(), self.get_texture_pace());
    self.begin_scenes(&drawn);

    let prepared: Vec<PreparedView> = self.prepare_views(gpu, &drawn, encoder, phases);
    let finishing: Instant = Instant::now();

    self.settle_scenes(&prepared);

    let readied: ReadiedViews = self.finish_views(gpu, prepared, encoder);

    phases.prepare += finishing.elapsed();

    readied
  }

  /// Returns the views to draw this frame: each viewport laid out in `windows`, and each running capture whatever its
  /// window shows.
  ///
  /// A scene's driving viewport comes first, and a viewport's own view comes before its capture, so a capture does not
  /// change what the windows show.
  fn list_drawn_views(&self, windows: &[WindowFrame]) -> Vec<DrawnView> {
    let shown = windows
      .iter()
      .flat_map(|window| window.drawn.iter())
      .map(|drawn| DrawnView {
        id: ViewId::Own(drawn.id),
        rect: drawn.rect,
        scene: self.viewports.get(&drawn.id).and_then(RenderViewport::get_shown_scene),
      });
    let captured = self
      .viewports
      .values()
      .filter(|viewport| viewport.is_capturing())
      .map(|viewport| DrawnView {
        id: ViewId::Capture(viewport.get_id()),
        rect: RenderRect::default(),
        scene: viewport.get_shown_scene(),
      });
    let mut drawn: Vec<DrawnView> = shown.chain(captured).collect();

    drawn.sort_by_key(|view| {
      let is_driving: bool = view
        .scene
        .and_then(|scene| self.scenes.get(&scene))
        .is_some_and(|scene| scene.level.get_driver() == Some(view.id.get_viewport()));

      (!is_driving, view.id.is_capture())
    });

    drawn
  }

  /// Steps each scene once by its first view in `drawn`, before any view reads it.
  ///
  /// Effects are stepped when any watching view sees them (`DrawnView::list_watching`). They run on workers while the
  /// views are readied, and the scene's settle waits for them.
  fn begin_scenes(&mut self, drawn: &[DrawnView]) {
    let mut simulated: Vec<RenderSceneId> = Vec::new();

    for DrawnView {
      id,
      rect,
      scene: scene_id,
    } in drawn
    {
      let (Some(scene_id), Some(viewport)) = (*scene_id, self.viewports.get(&id.get_viewport())) else {
        continue;
      };

      if !simulated.contains(&scene_id)
        && let Some(scene) = self.scenes.get_mut(&scene_id)
      {
        let (lighting, _): (Cow<'_, RenderLighting>, Option<&Arc<RenderLevelWeather>>) =
          Self::get_view_lighting(viewport.get_options(), viewport.get_world());
        let frustums: Vec<CameraFrustum> = DrawnView::list_watching(drawn, scene_id)
          .filter_map(|view| {
            let viewport: &RenderViewport = self.viewports.get(&view.id.get_viewport())?;

            Some(Self::get_camera_view(viewport, &view.rect).get_frustum())
          })
          .collect();

        scene.level.begin_frame(
          &Self::get_camera_view(viewport, rect),
          frustums,
          viewport.get_options(),
          &lighting,
          self.frame_threads.get_pool(),
        );
        simulated.push(scene_id);
      }
    }
  }

  /// Prepares each view of `drawn` and returns those that show a scene, with their requests.
  ///
  /// A view that draws nothing this frame has its offered time-sliced work withdrawn.
  fn prepare_views(
    &mut self,
    gpu: &mut GpuState,
    drawn: &[DrawnView],
    encoder: &mut FrameEncoder,
    phases: &mut FramePhases,
  ) -> Vec<PreparedView> {
    let mut prepared: Vec<PreparedView> = Vec::new();

    for DrawnView {
      id,
      rect,
      scene: scene_id,
    } in drawn
    {
      let Some(viewport) = self.viewports.get_mut(&id.get_viewport()) else {
        continue;
      };
      let scene: Option<&LevelScene> = scene_id
        .and_then(|scene| self.scenes.get(&scene))
        .map(|scene| &scene.level);

      self.time_slicer.set_owner(TimeSliceOwner::View(*id));

      let mut work: ViewWork<'_> = ViewWork {
        gpu: &mut *gpu,
        shaders: &self.shaders,
        encoder: &mut *encoder,
        time_slicer: &mut self.time_slicer,
        phases: &mut *phases,
      };
      let view: Option<PreparedView> = match id {
        ViewId::Own(_) => Self::ready_view(&mut work, viewport, scene, rect),
        ViewId::Capture(_) => Self::ready_capture_view(&mut work, viewport, scene),
      };

      if view.as_ref().is_none_or(|view| view.frame.is_none()) {
        self.time_slicer.withdraw(TimeSliceOwner::View(*id));
      }

      prepared.extend(view);
    }

    prepared
  }

  /// Finishes each view's frame after its scene settled.
  ///
  /// Returns the frames and, for each scene, the first view with a ready frame, which records the scene's own work.
  fn finish_views(&mut self, gpu: &GpuState, prepared: Vec<PreparedView>, encoder: &mut FrameEncoder) -> ReadiedViews {
    let mut readied: ReadiedViews = ReadiedViews {
      frames: Vec::new(),
      recorders: Vec::new(),
    };

    for PreparedView {
      id,
      scene: scene_id,
      asks,
      options,
      output,
      scale,
      frame,
    } in prepared
    {
      let view: Option<&mut SceneView> = self
        .viewports
        .get_mut(&id.get_viewport())
        .and_then(|viewport| viewport.get_view_mut(id));

      if let (Some(view), Some(scene)) = (view, self.scenes.get(&scene_id)) {
        view.finish_prepare(scene, &gpu.context.device, &mut *encoder, &options, &asks);
        view.finish_present(&scene.level, &gpu.textures, &options, (output, scale));
      }

      let Some(mut frame) = frame else {
        continue;
      };

      if readied.recorders.iter().all(|recorder| recorder.scene != scene_id) {
        frame.frame.is_scene_recorder = true;
        readied.recorders.push(SceneRecorder {
          scene: scene_id,
          view: id,
        });
      }

      readied.frames.push(frame);
    }

    readied
  }

  /// Settles the requests of each scene's views in the order they were prepared, the driving viewport's first.
  fn settle_scenes(&mut self, prepared: &[PreparedView]) {
    let mut settled: Vec<RenderSceneId> = Vec::new();

    for view in prepared {
      if settled.contains(&view.scene) {
        continue;
      }

      settled.push(view.scene);

      if let Some(scene) = self.scenes.get_mut(&view.scene) {
        let asks: Vec<&LightAsks> = prepared
          .iter()
          .filter(|asking| asking.scene == view.scene)
          .map(|asking| &asking.asks)
          .collect();

        scene.settle(&asks);
      }
    }
  }

  /// Returns the resolved and drawn sizes of a viewport that shows a scene in `rect`.
  ///
  /// The settings' output resolution applies first and the render scale second. Each side is limited to `most`, the
  /// device's largest texture.
  pub(super) fn get_scene_sizes(options: &RenderViewOptions, rect: &RenderRect, most: u32) -> ((u32, u32), RenderRect) {
    Self::fit_view_sizes(
      options.output.get_output_size((rect.width, rect.height)),
      options.output.upscaling.scale,
      rect,
      most,
    )
  }

  /// Returns the same sizes for a viewport without a scene, which is always drawn at its own size.
  fn get_grid_sizes(rect: &RenderRect, most: u32) -> ((u32, u32), RenderRect) {
    Self::fit_view_sizes((rect.width, rect.height), RenderScale::Native, rect, most)
  }

  /// Returns the resolved size, each side limited to `most`, and the size `render_scale` draws it at, placed at `rect`.
  fn fit_view_sizes(
    resolved: (u32, u32),
    render_scale: RenderScale,
    rect: &RenderRect,
    most: u32,
  ) -> ((u32, u32), RenderRect) {
    let resolved: (u32, u32) = (resolved.0.min(most), resolved.1.min(most));

    (
      resolved,
      RenderRect {
        width: render_scale.get_drawn(resolved.0),
        height: render_scale.get_drawn(resolved.1),
        ..*rect
      },
    )
  }

  /// Requests the textures of each viewport whose level opens with drawing skipped (`LevelScene::is_drawing_skipped`),
  /// so the level waits for them before it shows.
  pub(super) fn prefetch_skipped_view_textures(&mut self) {
    xrf_profiler::scope!("request view textures");

    let Some(RunningGpu { gpu, .. }) = &mut self.running else {
      return;
    };

    for viewport in self.viewports.values_mut() {
      let Some(scene) = viewport
        .get_shown_scene()
        .and_then(|scene| self.scenes.get(&scene))
        .map(|scene| &scene.level)
        .filter(|scene| scene.is_drawing_skipped())
      else {
        continue;
      };
      let Some(rect) = viewport.get_layout().map(|layout| layout.rect) else {
        continue;
      };
      let view: CameraView = Self::get_camera_view(viewport, &rect);
      let ViewportParts {
        options,
        world,
        view: Some(view_state),
        ..
      } = viewport.split()
      else {
        continue;
      };
      let options: Cow<'_, RenderViewOptions> = ViewLens::fit(options, &view);
      let (lighting, weather): (Cow<'_, RenderLighting>, Option<&Arc<RenderLevelWeather>>) =
        Self::get_view_lighting(&options, world);

      Self::ask_view_textures(
        (&mut gpu.textures, &mut gpu.weather_textures),
        scene,
        view_state,
        &options,
        (&lighting, weather),
      );
    }
  }

  /// Requests the textures a view samples besides its level's: the weather's, and the terrain heights when they are
  /// read.
  fn ask_view_textures(
    (textures, weather_textures): (&mut TextureCache, &mut WeatherTextureCache),
    scene: &LevelScene,
    view_state: &mut SceneView,
    options: &RenderViewOptions,
    (lighting, weather): (&RenderLighting, Option<&Arc<RenderLevelWeather>>),
  ) {
    view_state.request_textures(scene, weather_textures, lighting, weather, options);
    Self::ask_heights(textures, options);
  }

  /// Requests the sky that lights a level's capture, whose exposure is metered once, and returns whether each of its
  /// textures is uploaded or has failed.
  fn ask_sky(
    weather_textures: &mut WeatherTextureCache,
    scene: &LevelScene,
    options: &RenderViewOptions,
    lighting: &RenderLighting,
  ) -> bool {
    let assets: Arc<dyn RenderAssetSource> = Arc::clone(&scene.source) as Arc<dyn RenderAssetSource>;

    weather_textures.request_sky(&lighting.sky, options.show.is_clouded, &assets)
  }

  /// Requests the terrain heights when a view's parallax occlusion or the heights' debug view reads them.
  fn ask_heights(textures: &mut TextureCache, options: &RenderViewOptions) {
    if options.features.parallax.is_occlusion() || options.mode.debug_view == RenderDebugView::HeightMaps {
      textures.want_heights();
    }
  }

  /// Readies a view's graph frame, with at most one pick drawn from this frame's culled clusters.
  ///
  /// The pick narrows the view's camera to its texel in the viewport's rectangle, at the viewport's `scale`. When no
  /// readback is free, `pick` is left in place for the next frame.
  fn ready_pick(
    work: &mut ViewWork<'_>,
    id: ViewId,
    view_state: &mut SceneView,
    pick: &mut Option<PendingPick>,
    framing: &SceneViewFraming<'_>,
    scale: f32,
  ) -> Option<ReadiedView> {
    let (view, rect): (&CameraView, &RenderRect) = (&framing.view, &framing.rect);
    let switches: Vec4 = CameraUniform::get_switches(framing.options);
    let (device, view_layout): (&wgpu::Device, &wgpu::BindGroupLayout) =
      (&work.gpu.context.device, &work.gpu.view_layout);
    let encoder: &mut FrameEncoder = &mut *work.encoder;
    let drawn: Option<DrawnPick> = pick.take().map(|pick| {
      let ndc: Vec2 = Vec2::new(
        (pick.x * scale + 0.5) / rect.width as f32 * 2.0 - 1.0,
        1.0 - (pick.y * scale + 0.5) / rect.height as f32 * 2.0,
      );

      DrawnPick {
        pick,
        unprojection: PickUnprojection { view: *view, ndc },
      }
    });
    let camera: Option<CameraUniform> = drawn.as_ref().map(|drawn| {
      let narrowed: CameraView = view.narrow_to(
        drawn.unprojection.ndc,
        Vec2::new(2.0 / rect.width as f32, 2.0 / rect.height as f32),
      );
      let pixel: RenderRect = RenderRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
      };

      CameraUniform::new(&narrowed, pixel, switches)
    });
    let readied: Option<ReadiedFrame> = view_state.begin_frame(
      device,
      encoder,
      drawn.as_ref().zip(camera.as_ref()).map(|(drawn, camera)| ViewPick {
        camera,
        view_layout,
        is_through: drawn.pick.is_through,
      }),
    );

    match (readied, drawn) {
      (Some(frame), Some(drawn)) if frame.pick_slot.is_some() => Some(ReadiedView {
        id,
        frame,
        pick: Some(drawn),
      }),
      (readied, drawn) => {
        *pick = drawn.map(|drawn| drawn.pick);

        readied.map(|frame| ReadiedView { id, frame, pick: None })
      }
    }
  }

  /// Returns the camera view of a viewport over its whole rectangle `rect`.
  ///
  /// The far plane of a lit and fogged level lies where its fog is total, or at the weather's far plane, as in the
  /// engine. A capture without a rectangle gets a square view, and an object shown live is seen from where its picture
  /// is taken.
  pub(super) fn get_camera_view(viewport: &RenderViewport, rect: &RenderRect) -> CameraView {
    if let Some(object) = viewport.get_options().asset.object {
      return ObjectShot::new_live(object, (rect.width, rect.height)).get_view();
    }

    viewport.get_world().camera.to_view(
      rect.width.max(1) as f32 / rect.height.max(1) as f32,
      Self::get_far_limit(viewport),
    )
  }

  /// Returns the view distance limit of a viewport: where a lit and fogged level's fog is total, otherwise infinity.
  fn get_far_limit(viewport: &RenderViewport) -> f32 {
    let options: &RenderViewOptions = viewport.get_options();

    viewport
      .get_world()
      .lighting
      .fog
      .filter(|_| options.mode.is_lit && options.show.is_fogged)
      .map_or(f32::INFINITY, |fog| fog.get_total_distance())
  }

  /// Readies a viewport's own frame of its scene: camera, weather textures, features, and a pick if one waits.
  ///
  /// `rect` is the viewport's whole rectangle. Returns `None` when it shows no scene or draws nothing this frame.
  fn ready_view(
    work: &mut ViewWork<'_>,
    viewport: &mut RenderViewport,
    scene: Option<&LevelScene>,
    rect: &RenderRect,
  ) -> Option<PreparedView> {
    let sequence: Option<&SequenceJob> = viewport.get_sequence();

    // A sequence waiting for its readbacks draws nothing and holds its time.
    if sequence.is_some_and(|sequence| !sequence.is_drawing()) {
      return None;
    }

    let reference: Option<(u32, u32)> = sequence.and_then(SequenceJob::get_reference);
    let is_restarted: bool = sequence.is_some_and(SequenceJob::is_starting);
    let id: ViewId = ViewId::Own(viewport.get_id());
    let device: &wgpu::Device = &work.gpu.context.device;
    let scale: f32 = viewport.get_scale();
    let view: CameraView = Self::get_camera_view(viewport, rect);
    let mut options: RenderViewOptions = ViewLens::fit(viewport.get_options(), &view).into_owned();

    // A reference is drawn at the resolved size, which a temporal resolve converges to.
    if reference.is_some() {
      options.output.upscaling.scale = RenderScale::Native;
    }

    let switches: Vec4 = CameraUniform::get_switches(&options);
    let most: u32 = device.limits().max_texture_dimension_2d;
    let (resolved, drawn_rect): ((u32, u32), RenderRect) = match scene {
      Some(_) => Self::get_scene_sizes(&options, rect, most),
      None => Self::get_grid_sizes(rect, most),
    };
    // One pick is taken per frame that draws a scene, and put back if it is not drawn.
    let mut pick: Option<PendingPick> = scene
      .filter(|_| viewport.get_shown_view().is_some())
      .and_then(|_| viewport.take_pick());
    let ViewportParts {
      world,
      overlays,
      selection,
      scene: scene_id,
      view: view_state,
      binding,
      ..
    } = viewport.split();
    let binding: &ViewBinding = binding.get_or_insert_with(|| ViewBinding::new(device, &work.gpu.view_layout));
    let (Some(scene), Some(scene_id), Some(view_state)) = (scene, scene_id, view_state) else {
      // Without a scene only the grid is drawn, which needs just the camera.
      let unjittered: Mat4 = view.get_view_projection();

      binding.write(
        work.encoder,
        &CameraUniform::new(&view, drawn_rect, switches)
          .with_wireframe(options.mode.is_wireframe)
          .with_surface_color(options.mode.surface_color)
          .with_motion(ViewMotion::still(view.view, unjittered, unjittered))
          .with_asset_view(&options, drawn_rect.height as f32 / rect.height.max(1) as f32),
      );

      return None;
    };
    let (lighting, weather): (Cow<'_, RenderLighting>, Option<&Arc<RenderLevelWeather>>) =
      Self::get_view_lighting(&options, world);

    if is_restarted {
      view_state.restart_motion();
    }

    view_state.sample_reference(reference);

    let framing: SceneViewFraming<'_> = SceneViewFraming {
      view,
      first_person: world.camera.first_person_field_of_view,
      jumps: world.camera.jumps,
      fade: world.camera.fade,
      rect: *rect,
      resolved,
      drawn: drawn_rect,
      options: &options,
      lighting: &lighting,
      lighting_cuts: world.lighting_cuts,
      weather,
      overlays: Some(overlays),
      selection,
      weather_rate: world.clock_rate,
    };

    let asks: LightAsks = Self::prepare_scene_view(work, scene, &mut *view_state, binding, &framing);
    let frame: Option<ReadiedView> = Self::ready_pick(work, id, view_state, &mut pick, &framing, scale);
    let prepared: PreparedView = PreparedView {
      id,
      scene: scene_id,
      asks,
      options,
      output: *rect,
      scale,
      frame,
    };

    if let Some(pick) = pick {
      viewport.return_pick(pick);
    }

    Some(prepared)
  }

  /// Readies the frame of a viewport's capture, drawn through its current shot with the capture's look and lighting.
  ///
  /// Returns `None` while the capture waits for its scene or its last readbacks.
  fn ready_capture_view(
    work: &mut ViewWork<'_>,
    viewport: &mut RenderViewport,
    scene: Option<&LevelScene>,
  ) -> Option<PreparedView> {
    let id: ViewId = ViewId::Capture(viewport.get_id());
    let scale: f32 = viewport.get_scale();
    let scene: &LevelScene = scene?;
    let ViewportParts {
      capture,
      world,
      options,
      scene: scene_id,
      ..
    } = viewport.split();
    let scene_id: RenderSceneId = scene_id?;
    // A capture of a scene that is not shown yet waits for it.
    let capture: &mut CaptureJob = capture.filter(|capture| capture.get_scene() == scene_id)?;

    // A capture starts on a fully loaded scene: an object is framed by everything it draws, and a level would miss the
    // sectors still streaming in. A viewport shows both while they still load.
    if capture.is_starting() {
      // Asked for before the scene is ready, so both load at once.
      let is_lit: bool =
        capture.is_of_object() || Self::ask_sky(&mut work.gpu.weather_textures, scene, options, &world.lighting);

      if !is_lit || !scene.is_ready(&work.gpu.textures) {
        return None;
      }
    }

    // A level's shot waits for its textures' mips, with those of every shown level. An object's are not streamed.
    if !capture.is_of_object() && !work.gpu.is_streaming_settled() {
      return None;
    }

    let shot: CaptureShot = capture.get_drawn_shot()?;
    let view: CameraView = shot.get_view();
    let look: RenderViewOptions = if capture.is_metering() {
      shot.apply_metering_look(options)
    } else {
      shot.apply_look(options)
    };
    let options: RenderViewOptions = ViewLens::fit(&look, &view).into_owned();
    let device: &wgpu::Device = &work.gpu.context.device;
    let queue: &wgpu::Queue = &work.gpu.context.queue;
    let (width, height): (u32, u32) = shot.get_drawn_size();
    let rect: RenderRect = RenderRect {
      x: 0,
      y: 0,
      width,
      height,
    };
    let (resolved, drawn_rect): ((u32, u32), RenderRect) =
      Self::get_scene_sizes(&options, &rect, device.limits().max_texture_dimension_2d);
    let view_layout: &wgpu::BindGroupLayout = &work.gpu.view_layout;
    let (view_state, binding): (&mut SceneView, &ViewBinding) = capture.get_view_mut(|| {
      (
        SceneView::new(device, queue, view_layout),
        ViewBinding::new(device, view_layout),
      )
    });
    let (lighting, weather): (Cow<'_, RenderLighting>, Option<&Arc<RenderLevelWeather>>) =
      Self::get_view_lighting(&options, world);
    let lighting: Cow<'_, RenderLighting> = shot.apply_lighting(lighting);

    let asks: LightAsks = Self::prepare_scene_view(
      work,
      scene,
      &mut *view_state,
      binding,
      &SceneViewFraming {
        view,
        // A capture uses its own camera, which first-person objects do not follow.
        first_person: None,
        jumps: CameraJumps::default(),
        fade: 0.0,
        rect,
        resolved,
        drawn: drawn_rect,
        options: &options,
        lighting: &lighting,
        lighting_cuts: 0,
        weather,
        overlays: None,
        selection: None,
        weather_rate: world.clock_rate,
      },
    );
    let frame: Option<ReadiedView> = view_state
      .begin_frame(&work.gpu.context.device, work.encoder, None)
      .map(|frame| ReadiedView { id, frame, pick: None });

    Some(PreparedView {
      id,
      scene: scene_id,
      asks,
      options,
      output: rect,
      scale,
      frame,
    })
  }

  /// Prepares one view of a scene: its camera with jitter and motion, its textures and overlays, its features, and its
  /// offers of time-sliced work.
  ///
  /// Loading and preparing are timed in the frame's phases. Returns the view's requests to the scene.
  fn prepare_scene_view(
    work: &mut ViewWork<'_>,
    scene: &LevelScene,
    view_state: &mut SceneView,
    binding: &ViewBinding,
    framing: &SceneViewFraming<'_>,
  ) -> LightAsks {
    let gpu: &mut GpuState = &mut *work.gpu;
    let shaders: &ShaderLibrary = work.shaders;
    let encoder: &mut FrameEncoder = &mut *work.encoder;
    let time_slicer: &mut TimeSliceScheduler = &mut *work.time_slicer;
    let phases: &mut FramePhases = &mut *work.phases;
    let SceneViewFraming {
      view,
      first_person,
      jumps,
      fade,
      rect,
      resolved,
      drawn: drawn_rect,
      options,
      lighting,
      lighting_cuts,
      weather,
      overlays,
      selection,
      weather_rate,
    } = *framing;
    let device: &wgpu::Device = &gpu.context.device;
    let queue: &wgpu::Queue = &gpu.context.queue;
    let switches: Vec4 = CameraUniform::get_switches(options);
    // Temporal jitter moves the samples of scene passes, but not the view that the history is measured by.
    let jitter: Vec2 = view_state.next_jitter(
      options,
      resolved.0 as f32 / drawn_rect.width.max(1) as f32,
      gpu.context.dlss.get(),
    );
    let drawn: CameraView = view.jittered(jitter, Vec2::new(drawn_rect.width as f32, drawn_rect.height as f32));
    let first_person: Option<FirstPersonLens> = FirstPersonLens::of(&view, first_person);
    let motion: ViewMotion = view_state.next_motion(&view, drawn.get_view_projection(), jumps);

    view_state.follow_lighting(lighting_cuts);
    view_state.set_scene_settleable(scene.is_settleable(&gpu.textures) && gpu.is_streaming_settled());

    view_state.set_fade(fade);
    let selected: Option<StaticSelection> = view_state.resolve_selection(scene, selection).cloned();
    // Direction to the sun in view space, for the relief shadows of parallax occlusion.
    let to_sun: Vec3 = drawn.view.transform_vector3(-lighting.get_sun_direction());

    binding.write(
      encoder,
      &CameraUniform::new(&drawn, drawn_rect, switches)
        .with_parallax(&options.features.parallax, to_sun)
        .with_terrain(&options.features.terrain)
        .with_selection(selected.as_ref())
        .with_wireframe(options.mode.is_wireframe)
        .with_surface_color(options.mode.surface_color)
        .with_linear_scene(options.is_scene_linear())
        .with_physical_light(options)
        .with_light_view(options.mode.debug_view)
        .with_texture_bias(view_state.get_texture_bias())
        .with_motion(motion)
        .with_first_person(first_person)
        .with_asset_view(options, drawn_rect.height as f32 / rect.height.max(1) as f32),
    );

    let loading: Instant = Instant::now();

    {
      xrf_profiler::scope!("load");

      if let Some(overlays) = overlays {
        view_state.set_overlays(scene, device, &overlays.overlays, overlays.version, selection);
      }

      view_state.set_helpers(
        device,
        HelperSources {
          helpers: &scene.helpers,
          sounding: &scene.sounding,
          statics: &scene.statics,
          options: &options.helpers,
          marks_layout: gpu.scene.gbuffer.get_marks_layout(),
        },
      );

      Self::ask_view_textures(
        (&mut gpu.textures, &mut gpu.weather_textures),
        scene,
        view_state,
        options,
        (lighting, weather),
      );
    }
    phases.load += loading.elapsed();

    let preparing: Instant = Instant::now();
    let asks: LightAsks = {
      xrf_profiler::scope!("prepare");

      let asks: LightAsks = view_state.prepare(
        scene,
        encoder,
        &ViewPrepare {
          device,
          queue,
          dlss: gpu.context.dlss.get(),
          passes: gpu.get_level_passes(shaders),
          view: &view,
          first_person,
          drawn: (drawn_rect.width, drawn_rect.height),
          resolved,
          output: rect,
          options,
          lighting,
          weather,
          weather_textures: gpu.weather_textures.scoped(scene.source.as_ref()),
          weather_rate,
        },
      );
      view_state.offer_time_sliced(scene, device, time_slicer, &gpu.view_layout);

      asks
    };

    phases.prepare += preparing.elapsed();

    asks
  }

  /// Returns the lighting and weather of a view: a live object's studio or an asset viewer's rig, both without weather,
  /// or the world's.
  fn get_view_lighting<'a>(
    options: &RenderViewOptions,
    world: &'a RenderViewFrame,
  ) -> (Cow<'a, RenderLighting>, Option<&'a Arc<RenderLevelWeather>>) {
    if let Some(object) = &options.asset.object {
      return (Cow::Owned(ObjectCaptureLook::create_lighting(object)), None);
    }

    match options.asset.lighting.as_ref() {
      Some(rig) => (Cow::Owned(RenderLighting::for_asset(rig)), None),
      None => (Cow::Borrowed(&world.lighting), world.weather.as_ref()),
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_renderer_contract::{RenderRect, RenderSceneId, RenderViewportId};

  use super::DrawnView;
  use crate::frame::view_id::ViewId;

  fn draw(id: ViewId, scene: u32) -> DrawnView {
    DrawnView {
      id,
      rect: RenderRect::default(),
      scene: Some(RenderSceneId(scene)),
    }
  }

  fn list_watching(drawn: &[DrawnView], scene: u32) -> Vec<ViewId> {
    DrawnView::list_watching(drawn, RenderSceneId(scene))
      .map(|view| view.id)
      .collect()
  }

  // A capture beside window views changes nothing they show; one drawn alone steps its scene, so it watches.
  #[test]
  fn every_own_view_of_a_scene_watches_its_effects_and_a_capture_only_where_it_steps_them() {
    let own = |viewport: u32| ViewId::Own(RenderViewportId(viewport));
    let capture = |viewport: u32| ViewId::Capture(RenderViewportId(viewport));
    let drawn: [DrawnView; 6] = [
      draw(own(1), 1),
      draw(capture(1), 1),
      draw(own(2), 1),
      draw(own(3), 2),
      draw(capture(4), 3),
      draw(capture(5), 3),
    ];

    assert_eq!(list_watching(&drawn, 1), [own(1), own(2)]);
    assert_eq!(list_watching(&drawn, 2), [own(3)]);
    assert_eq!(list_watching(&drawn, 3), [capture(4)]);
  }
}
