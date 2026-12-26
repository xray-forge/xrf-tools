use serde::{Deserialize, Serialize};

/// Mouse buttons held during a drag, by their `PointerEvent` roles, which a left-handed mouse swaps.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldInputButtons {
  /// Main button, usually the left.
  pub main: bool,
  /// Secondary button, usually the right.
  pub secondary: bool,
  /// Auxiliary button, usually the wheel press.
  pub auxiliary: bool,
}

impl WorldInputButtons {
  pub const MAIN: Self = Self {
    main: true,
    secondary: false,
    auxiliary: false,
  };

  pub const SECONDARY: Self = Self {
    main: false,
    secondary: true,
    auxiliary: false,
  };

  pub const AUXILIARY: Self = Self {
    main: false,
    secondary: false,
    auxiliary: true,
  };

  pub const MAIN_AND_SECONDARY: Self = Self {
    main: true,
    secondary: true,
    auxiliary: false,
  };
}
