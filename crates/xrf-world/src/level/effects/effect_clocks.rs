use std::time::Duration;

/// Clocks of a level's effects at a frame: the level's, for functions of time, which a sequence may set, and the
/// engine's (`EngineClock`), for steps and waits, which never jumps.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EffectClocks {
  pub level: Duration,
  pub engine: Duration,
}
