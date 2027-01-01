use crate::tests::layers::module_layers::ModuleLayers;

impl ModuleLayers {
  /// The order of each of the renderer's crates, lowest crate first.
  pub(super) const RENDERER: &'static [(&'static str, Self)] = &[
    (
      "xrf-renderer-scene",
      Self {
        order: &["context", "frame", "lighting", "scene", "fixtures"],
      },
    ),
    (
      "xrf-renderer-features",
      Self {
        order: &["asset", "shader", "pass", "feature"],
      },
    ),
    (
      "xrf-renderer",
      Self {
        order: &["view", "capture", "viewport", "window", "thread"],
      },
    ),
  ];
}
