/// Frame state a reflection trace depends on beside its settings.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ReflectionTraceFrame {
  pub frame: u32,
  /// Whether the last frame's reflections are available.
  pub has_history: bool,
  /// Whether the last frame's scene is available.
  pub has_source: bool,
  /// Whether the device traces rays.
  pub can_trace: bool,
  pub is_wet: bool,
}
