use xrf_collections::BTreeSet;
use xrf_engine_target::XrayEngine;

/// Motions of one player hands visual, matched as the engine binds a HUD's `anm_*` fields.
#[derive(Debug, Default)]
pub(crate) struct PlayerHudMotions {
  names: BTreeSet<String>,
}

impl PlayerHudMotions {
  /// Number of numbered variants (`name1` to `name8`) the engine tries after the name itself.
  pub(crate) const VARIANTS: u32 = 8;

  /// Motion the extended engine binds for a name the hands lack (`player_hud_motion_container::load`).
  pub(crate) const IDLE_FALLBACK: &'static str = "hand_idle_doun";

  pub(crate) fn new(names: BTreeSet<String>) -> Self {
    Self { names }
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.names.is_empty()
  }

  /// Returns whether the hands have `base` or one of its numbered variants, among which the engine picks.
  pub(crate) fn plays(&self, base: &str) -> bool {
    self.names.contains(base) || (1..=Self::VARIANTS).any(|variant| self.names.contains(&format!("{base}{variant}")))
  }

  /// Returns whether `engine` binds the idle fallback for a name these hands lack. Only the extended engine has one;
  /// the vanilla engine asserts instead.
  pub(crate) fn falls_back(&self, engine: XrayEngine) -> bool {
    match engine {
      XrayEngine::Vanilla => false,
      XrayEngine::Extended => self.names.contains(Self::IDLE_FALLBACK),
    }
  }
}
