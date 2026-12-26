/// Way an effect stops: at once with its particles (`Stop(FALSE)`, then `Destroy`), or deferred, letting emitted
/// particles live out (`Stop(TRUE)`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ParticleStop {
  AtOnce,
  Deferred,
}

impl ParticleStop {
  /// Returns `Deferred` when `is_deferred`, else `AtOnce`.
  pub(crate) fn of(is_deferred: bool) -> Self {
    if is_deferred { Self::Deferred } else { Self::AtOnce }
  }
}
