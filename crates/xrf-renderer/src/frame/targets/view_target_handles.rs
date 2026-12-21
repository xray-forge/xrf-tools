use xrf_renderer_core::{FrameGraph, GraphBindings, GraphTexture, GraphTextureDescriptor};

use crate::frame::jitter_guard::JitterGuard;
use crate::frame::targets::previous_frame_handles::PreviousFrameHandles;
use crate::frame::targets::view_target_uses::ViewTargetUses;
use crate::frame::targets::view_targets::ViewTargets;

/// A view's targets as its frame graph knows them, once a frame, for every pass drawing into or reading them: the
/// G-buffer, depth, light and scene the view keeps, imported; and the targets each frame writes afresh, made in the
/// graph where the frame writes them and a texel of nothing in their place where it does not.
#[derive(Clone, Copy)]
pub(crate) struct ViewTargetHandles {
  /// The targets' size, which a pass's own transients take.
  pub size: (u32, u32),
  pub albedo: GraphTexture,
  pub normal: GraphTexture,
  pub material: GraphTexture,
  pub motion: GraphTexture,
  pub relief: GraphTexture,
  pub depth: GraphTexture,
  pub light: GraphTexture,
  /// The coloured specular the sun and the lamps reflect, beside their diffuse in `light`, at the anchored levels.
  pub specular: Option<GraphTexture>,
  /// A texel of nothing, for a pass binding a target the frame does not make.
  pub nothing: GraphTexture,
  pub scene: GraphTexture,
  /// How far the water and the distorting particles move what is seen through them, cleared at the frame's start.
  pub distortion: GraphTexture,
  /// The ambient occlusion's two half-size targets, searched into the first and denoised through the second.
  pub occlusion: [GraphTexture; 2],
  pub haze: GraphTexture,
  /// The last frame, none where no pass reads it, and none from the sun shafts on, which draw into its scene's target.
  pub previous: Option<PreviousFrameHandles>,
  /// `rt_Generic_1`: what combine, the sky and the sun shafts leave of the scene's light past the tonemap.
  pub high: GraphTexture,
  /// `rt_Bloom_1` and `rt_Bloom_2`, the engine's bloom built and blurred to and fro between them.
  pub bloom: [GraphTexture; 2],
}

impl ViewTargetHandles {
  /// Imports the targets the view keeps and makes the frame's own by `uses`, `nothing` standing in for what is not made,
  /// and tags those the view draws in its screen space as carrying the frame's jitter (`JitterGuard::JITTERED`).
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
    // What the view draws in its own screen space, at its size or half of it, under the frame's jitter; not the
    // placeholders, nor the haze and the bloom, made at a fixed size from what was drawn.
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

  /// The G-buffer's colour targets, in the order its draws attach them.
  pub(crate) fn get_gbuffer(&self) -> [GraphTexture; 5] {
    [self.albedo, self.normal, self.material, self.motion, self.relief]
  }
}
