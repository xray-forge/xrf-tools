use xray_level::LevelDetailsLight;

/// Outcome of lighting one slot (`LightThread::Execute`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetailSlotOutcome {
  /// The slot plants nothing and stays unlit.
  Unplanted,
  /// The slot plants something at zero density in every corner, so it is cleared and left unlit.
  Emptied,
  /// The slot's box touches no face of the ray model, so it is left unlit.
  Untouched,
  /// The slot is lit.
  Lit(LevelDetailsLight),
}
