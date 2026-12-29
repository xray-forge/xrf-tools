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
        file: "pass/view/camera_uniform.rs",
        uses: &["scene"],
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
        uses: &["feature"],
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
