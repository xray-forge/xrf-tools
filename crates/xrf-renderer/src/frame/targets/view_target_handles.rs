use xrf_renderer_core::{FrameGraph, GraphBindings, GraphTexture, GraphTextureDescriptor};

use crate::frame::jitter_guard::JitterGuard;
use crate::frame::targets::previous_frame_handles::PreviousFrameHandles;
use crate::frame::targets::view_target_uses::ViewTargetUses;
use crate::frame::targets::view_targets::ViewTargets;

/// Graph handles of a view's targets for one frame.
///
/// The targets the view keeps (G-buffer, depth, light and scene) are imported. The per-frame ones are created in the
/// graph when the frame writes them, and replaced by a one-texel placeholder when it does not.
#[derive(Clone, Copy)]
pub(crate) struct ViewTargetHandles {
  /// Size of the targets, also used for a pass's transient textures.
  pub size: (u32, u32),
  pub albedo: GraphTexture,
  pub normal: GraphTexture,
  pub material: GraphTexture,
  pub motion: GraphTexture,
  pub relief: GraphTexture,
  pub depth: GraphTexture,
  pub light: GraphTexture,
  /// Coloured specular light of the sun and lamps, split from the diffuse in `light` at the anchored light levels.
  pub specular: Option<GraphTexture>,
  /// One-texel placeholder for targets the frame does not create.
  pub nothing: GraphTexture,
  pub scene: GraphTexture,
  /// Screen offsets that water and distorting particles apply to the scene behind them, cleared at the frame's start.
  pub distortion: GraphTexture,
  /// Two half-size ambient occlusion targets: the raw result and the denoised one.
  pub occlusion: [GraphTexture; 2],
  pub haze: GraphTexture,
  /// Previous frame, when a pass reads it; `None` from the sun shafts on, which draw into its scene target.
  pub previous: Option<PreviousFrameHandles>,
  /// `rt_Generic_1`: scene light above the tonemap's range, written by combine, the sky and the sun shafts.
  pub high: GraphTexture,
  /// `rt_Bloom_1` and `rt_Bloom_2`, between which the engine's bloom is built and blurred.
  pub bloom: [GraphTexture; 2],
}

impl ViewTargetHandles {
  /// Imports the view's own targets and creates the frame's according to `uses`, with `nothing` as the placeholder.
  ///
  /// Targets drawn in the view's screen space are tagged `JitterGuard::JITTERED`.
  pub(crate) fn import<'r>(
    graph: &mut FrameGraph<'_>,
    bindings: &mut GraphBindings<'r>,
    targets: &'r ViewTargets,
    uses: ViewTargetUses,
    nothing: &'r wgpu::TextureView,
  ) -> Self {
    let (width, height) = (targets.width, targets.height);
    let half: (u32, u32) = (width.div_ceil(2), height.div_ceil(2));
    let mut import = |label: &'static str, view: &'r wgpu::TextureView| bindings.import_view(&mut *graph, label, view);
    let albedo: GraphTexture = import("albedo", &targets.albedo);
    let normal: GraphTexture = import("normal", &targets.normal);
    let material: GraphTexture = import("material", &targets.material);
    let motion: GraphTexture = import("motion", &targets.motion);
    let relief: GraphTexture = import("relief", &targets.relief);
    let depth: GraphTexture = import("depth", &targets.depth);
    let light: GraphTexture = import("light", &targets.light);
    let scene: GraphTexture = import("scene", &targets.scene);
    let previous: Option<PreviousFrameHandles> = targets.previous.as_ref().map(|previous| PreviousFrameHandles {
      scene: import("scene", &previous.scene),
      depth: import("previous depth", &previous.depth),
    });
    let nothing: GraphTexture = import("nothing", nothing);
    let mut create = |label: &'static str, (width, height): (u32, u32), format: wgpu::TextureFormat| {
      graph.create_texture(GraphTextureDescriptor::new_2d(label, width, height, format))
    };

    let handles: Self = Self {
      size: (width, height),
      albedo,
      normal,
      material,
      motion,
      relief,
      depth,
      light,
      specular: uses
        .is_specular_split
        .then(|| create("specular light", (width, height), ViewTargets::LIGHT)),
      nothing,
      scene,
      distortion: create("distortion", (width, height), ViewTargets::DISTORTION),
      occlusion: if uses.is_occluded {
        [
          create("ambient occlusion", half, ViewTargets::OCCLUSION),
          create("ambient occlusion denoised", half, ViewTargets::OCCLUSION),
        ]
      } else {
        [nothing; 2]
      },
      haze: if uses.is_hazed {
        create("sky haze", ViewTargets::HAZE_SIZE, ViewTargets::HAZE)
      } else {
        nothing
      },
      previous,
      high: create("high", (width, height), ViewTargets::HIGH),
      bloom: if uses.is_engine_bloomed {
        [
          create("bloom", ViewTargets::BLOOM_SIZE, ViewTargets::BLOOM),
          create("bloom blurred", ViewTargets::BLOOM_SIZE, ViewTargets::BLOOM),
        ]
      } else {
        [nothing; 2]
      },
    };
    // Targets drawn in the view's own screen space, at full or half size, and so under the frame's jitter. The haze and
    // the bloom have fixed sizes, and the placeholders are not drawn.
    let drawn: Vec<GraphTexture> = handles
      .get_gbuffer()
      .into_iter()
      .chain([
        handles.depth,
        handles.light,
        handles.scene,
        handles.distortion,
        handles.high,
      ])
      .chain(handles.specular)
      .chain(uses.is_occluded.then_some(handles.occlusion).into_iter().flatten())
      .collect();

    for texture in drawn {
      graph.tag_texture(texture, JitterGuard::JITTERED);
    }

    handles
  }

  /// Returns the G-buffer's colour targets in attachment order.
  pub(crate) fn get_gbuffer(&self) -> [GraphTexture; 5] {
    [self.albedo, self.normal, self.material, self.motion, self.relief]
  }
}
