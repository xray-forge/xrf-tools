use std::collections::BTreeMap;

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_job::parallel::ThreadPool;
use xrf_renderer_core::{
  CompiledGraph, ExecutedGraph, FrameGraph, GraphBindings, GraphCompileOptions, GraphDeclaration, GraphOwner,
  GraphRuntime,
};

use crate::contract::viewport::render_viewport_id::RenderViewportId;
use crate::feature::image::present::present_parameters::PresentParameters;
use crate::host::world::render_scene_id::RenderSceneId;
use crate::pass::window::overlay_parameters::OverlayParameters;
use crate::scene::level::level_scene::LevelScene;
use crate::shader::shader_library::ShaderLibrary;
use crate::thread::copies::capture_copy::CaptureCopy;
use crate::thread::gpu::gpu_state::GpuState;
use crate::thread::gpu::window_surfaces::WindowSurfaces;
use crate::thread::views::readied_view::ReadiedView;
use crate::view::record::scene_output::SceneOutput;
use crate::view::scene_view::SceneView;
use crate::viewport::render_viewport::RenderViewport;
use crate::viewport::ui_overlay::viewport_ui_overlay::ViewportUiOverlay;
use crate::window::composed_overlays::ComposedOverlays;
use crate::window::composed_view::ComposedView;
use crate::window::render_window::RenderWindow;
use crate::window::window_backdrop::WindowBackdrop;
use crate::window::window_frame::WindowFrame;
use crate::window::window_passes::WindowPasses;
use crate::window::window_viewport::WindowViewport;

mod frame_recorder_copies;

/// Records one frame's graph: each viewport's frame, its passes timed as its own, then each window composed of them and
/// what is copied out of them; executed whole.
pub(crate) struct FrameRecorder<'r, 'a> {
  viewports: &'a BTreeMap<RenderViewportId, RenderViewport>,
  gpu: &'a GpuState,
  runtime: &'r mut GraphRuntime,
  graph: FrameGraph<'a>,
  bindings: GraphBindings<'a>,
  /// What each viewport's frame left, of those that drew a scene.
  outputs: HashMap<RenderViewportId, SceneOutput>,
  /// Whether a view's targets were made again at another size this frame.
  is_resized: bool,
}

impl<'r, 'a> FrameRecorder<'r, 'a> {
  pub(crate) fn new(
    viewports: &'a BTreeMap<RenderViewportId, RenderViewport>,
    gpu: &'a GpuState,
    runtime: &'r mut GraphRuntime,
  ) -> Self {
    Self {
      viewports,
      gpu,
      runtime,
      graph: FrameGraph::new(),
      bindings: GraphBindings::new(),
      outputs: HashMap::new(),
      is_resized: false,
    }
  }

  /// Records the frame of every viewport readied this frame (`frames`), of `scenes`.
  pub(crate) fn record_views(
    &mut self,
    frames: &[ReadiedView],
    scenes: &'a HashMap<RenderSceneId, LevelScene>,
    shaders: &'a ShaderLibrary,
  ) {
    let gpu: &'a GpuState = self.gpu;

    for ReadiedView {
      viewport: id, frame, ..
    } in frames
    {
      let Some(viewport) = self.viewports.get(id) else {
        continue;
      };
      let Some((scene_id, view, binding)) = viewport.get_drawn_view() else {
        continue;
      };
      let Some(scene) = scenes.get(&scene_id) else {
        continue;
      };

      self.graph.begin_owner(viewport.get_graph_owner());
      self.is_resized |= view.is_resized();

      let output: Option<SceneOutput> = view.record(
        scene,
        GraphDeclaration::new(&mut self.graph, &mut self.bindings, &mut *self.runtime),
        gpu.get_level_passes(shaders),
        binding,
        &gpu.textures,
        frame,
      );

      self.outputs.extend(output.map(|output| (*id, output)));
    }
  }

  /// Whether the viewport `id` drew a scene this frame.
  pub(crate) fn is_drawn(&self, id: RenderViewportId) -> bool {
    self.outputs.contains_key(&id)
  }

  /// Declares each of `windows` composed into its image, in `targets` in the same order, none for a window that gave
  /// none, and those of `captures` it shows copied out of it. What is declared from here on is the frame's own, whose
  /// time belongs to no viewport.
  pub(crate) fn declare_windows(
    &mut self,
    windows: &[WindowFrame],
    targets: &'a [Option<wgpu::TextureView>],
    surfaces: &'a WindowSurfaces,
    captures: &'a [CaptureCopy],
  ) {
    let gpu: &'a GpuState = self.gpu;

    self.graph.begin_owner(GraphOwner::Frame);

    for (window, target) in windows.iter().zip(targets) {
      let (Some(target), Some(grid)) = (target, gpu.get_grid(window.target.format)) else {
        continue;
      };
      // A viewport capturing is left to the backdrop: its frames are the capture's shots.
      let composed: Vec<ComposedView<'a>> = window
        .drawn
        .iter()
        .filter(|drawn| !self.viewports.get(&drawn.id).is_some_and(RenderViewport::is_capturing))
        .filter_map(|drawn| self.compose_view(*drawn))
        .collect();
      let backdrop: Option<&WindowBackdrop> = surfaces
        .swapchains
        .get(&window.key)
        .and_then(RenderWindow::get_backdrop)
        .filter(|_| window.is_backdrop_painted);
      let ui_overlays: Vec<&ViewportUiOverlay> = self
        .viewports
        .values()
        .filter(|viewport| viewport.get_window() == window.key)
        .map(RenderViewport::get_ui_overlay)
        .filter(|ui_overlay| ui_overlay.is_drawn())
        .collect();

      window.declare(
        GraphDeclaration::new(&mut self.graph, &mut self.bindings, &mut *self.runtime),
        target,
        backdrop,
        composed,
        ui_overlays,
        WindowPasses {
          backdrop: &gpu.backdrop,
          present: &gpu.present,
          overlay: &gpu.overlay,
          grid,
          ui_overlay: &surfaces.ui_overlay,
        },
        captures
          .iter()
          .filter(|copy| !copy.capture.is_screenshot() && window.is_drawn(copy.viewport))
          .map(|copy| &copy.capture),
      );
    }
  }

  /// Compiles what was recorded, hands `describe` the graph it came to, and executes it inside `pool`, where its encode
  /// groups record; where none is given, on whatever pool the calling thread reaches.
  ///
  /// # Errors
  ///
  /// Returns an error when the graph does not compile or a pass of it fails.
  pub(crate) fn execute(
    self,
    options: &GraphCompileOptions,
    pool: Option<&ThreadPool>,
    describe: impl FnOnce(&CompiledGraph<'a>),
  ) -> XrfResult<ExecutedGraph> {
    let Self {
      gpu,
      runtime,
      graph,
      bindings,
      is_resized,
      ..
    } = self;
    let executed: XrfResult<ExecutedGraph> = graph.compile(options).and_then(|compiled| {
      describe(&compiled);

      let execute = || compiled.execute((&gpu.context.device, &gpu.context.queue), runtime, &bindings);

      match pool {
        Some(pool) => pool.install(execute),
        None => execute(),
      }
    });

    // One graph draws every viewport, so after a resize its unused resources are freed now rather than frames later,
    // which a window drag can slow to a few a second.
    if is_resized {
      runtime.forget_unused();
    }

    executed
  }

  /// A viewport as its window composes it: its picture from the frame it left and its overlays over it, or its grid
  /// where it drew none; over its whole rectangle, cropped to the part the window shows.
  fn compose_view(&self, WindowViewport { id, rect, shown }: WindowViewport) -> Option<ComposedView<'a>> {
    let viewport: &'a RenderViewport = self.viewports.get(&id)?;
    let level: Option<&'a SceneView> = viewport.get_shown_view();
    let output: Option<&SceneOutput> = self.outputs.get(&id);

    Some(ComposedView {
      binding: viewport.get_binding()?,
      present: output.map(|output| self.get_present_parameters(output)),
      overlays: output
        .zip(level.and_then(SceneView::get_overlays))
        .map(|(output, overlays)| ComposedOverlays {
          parameters: OverlayParameters {
            depth_target: output.targets.depth,
            present: output.present,
            lighting: output.lighting,
          },
          overlays,
        }),
      helpers: output.and(level).map(SceneView::get_helper_draws).unwrap_or_default(),
      rect,
      shown,
    })
  }

  /// What the present pass reads of a viewport's frame (`output`).
  fn get_present_parameters(&self, output: &SceneOutput) -> PresentParameters<'a> {
    PresentParameters {
      scene: output.scene,
      depth_target: output.targets.depth,
      albedo_target: output.targets.albedo,
      normal_target: output.targets.normal,
      material_target: output.targets.material,
      light_target: output.targets.light,
      occlusion_target: output.targets.occlusion[0],
      present: output.present,
      upscaled: output.shown,
      motion_target: output.targets.motion,
      bloom_target: output.bloom,
      bloom_sampler: self.gpu.present.get_bloom_sampler(),
      indirect_light: output.indirect_light,
      reflections: output.reflections,
      reflection_ends: output.reflection_ends,
      mark_target: output.marks,
    }
  }
}
