use crate::tests::layers::layer_exception::LayerException;
use crate::tests::layers::module_layers::ModuleLayers;

impl ModuleLayers {
  /// The renderer's own order. An exception goes once its file moves or takes what it needs from its caller; none is
  /// added.
  pub(super) const RENDERER: Self = Self {
    order: &[
      "context", "shader", "asset", "frame", "lighting", "pass", "scene", "feature", "view", "capture", "viewport",
      "window", "thread",
    ],
    exceptions: &[
      LayerException {
        file: "context/gpu_context.rs",
        uses: &["frame"],
      },
      LayerException {
        file: "context/gpu_requirements.rs",
        uses: &["frame"],
      },
      LayerException {
        file: "frame/readback/pick_pass.rs",
        uses: &["feature", "scene"],
      },
      LayerException {
        file: "frame/static_scene_handles.rs",
        uses: &["feature", "scene"],
      },
      LayerException {
        file: "frame/time_slicing/time_slice_owner.rs",
        uses: &["view"],
      },
      LayerException {
        file: "lighting/lamp/light_animation.rs",
        uses: &["scene"],
      },
      LayerException {
        file: "lighting/sun/sun_cascade.rs",
        uses: &["scene"],
      },
      LayerException {
        file: "lighting/sun/sun_level_extent.rs",
        uses: &["scene"],
      },
      LayerException {
        file: "lighting/sun/sun_motion.rs",
        uses: &["scene"],
      },
      LayerException {
        file: "lighting/wind/foliage_wind.rs",
        uses: &["feature", "scene"],
      },
      LayerException {
        file: "lighting/wind/grass_wind.rs",
        uses: &["feature", "scene"],
      },
      LayerException {
        file: "pass/frame_lighting/lighting_frame.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "pass/frame_lighting/lighting_uniform.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "pass/frame_lighting/picture_law.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "pass/level_passes.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "pass/stand_ins.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "pass/view/camera_uniform.rs",
        uses: &["scene"],
      },
      LayerException {
        file: "pass/window/backdrop_pass.rs",
        uses: &["window"],
      },
      LayerException {
        file: "pass/window/overlay_draw.rs",
        uses: &["scene"],
      },
      LayerException {
        file: "pass/window/overlay_parameters.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "pass/window/overlay_pass.rs",
        uses: &["scene"],
      },
      LayerException {
        file: "pass/window/ui_overlay_pass.rs",
        uses: &["viewport"],
      },
      LayerException {
        file: "scene/level/level_grass.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "scene/level/level_scene.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "scene/level/level_scene/level_scene_updates.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "scene/level/page/helpers/view/helper_marks_pass.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "scene/level/particles/level_particles.rs",
        uses: &["feature", "thread"],
      },
      LayerException {
        file: "scene/level/scene_asks.rs",
        uses: &["feature"],
      },
      LayerException {
        file: "scene/static_scene/trace/static_trace.rs",
        uses: &["feature"],
      },
    ],
  };
}
