use crate::console_family::ConsoleFamily;

/// Family whose context wraps the context of inner family `F`, so `ConsoleRegistry::wrap` can run `F`'s commands in it.
///
/// A wrapped command reads its development gate and supplied lists from the inner context. `help` and completion read
/// the outer one, which must return the same `is_development` and supplied lists.
pub trait ConsoleWraps<F: ConsoleFamily>: ConsoleFamily {
  /// Returns the inner context that `context` wraps.
  fn get_inner<'s, 'a: 's>(context: &'s mut Self::Context<'a>) -> &'s mut F::Context<'a>;
}
