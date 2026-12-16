use crate::console_family::ConsoleFamily;

/// A family whose context wraps an inner family `F`'s context, so `F`'s commands run in it once wrapped
/// (`ConsoleRegistry::wrap`). A wrapped command runs in the inner context alone, its development gate and supplied lists
/// read from there; `help` and completion still read the outer context, which answers `is_development` and the inner
/// family's supplied lists as the inner one does.
pub trait ConsoleWraps<F: ConsoleFamily>: ConsoleFamily {
  /// The inner context `context` wraps, for a wrapped command's run.
  fn get_inner<'s, 'a: 's>(context: &'s mut Self::Context<'a>) -> &'s mut F::Context<'a>;
}
