use crate::tests::layers::module_layers::ModuleLayers;

impl ModuleLayers {
  /// The renderer's own order.
  pub(super) const RENDERER: Self = Self {
    order: &[
      "context", "shader", "asset", "frame", "lighting", "scene", "pass", "feature", "view", "capture", "viewport",
      "window", "thread",
    ],
  };
}
