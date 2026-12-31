/// Look of a gun in the player's hands. X-Ray has the motions of all three in one hud section, by the ends of their
/// keys, and here each is a hud of its own.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum WeaponHudLook {
  /// Of a gun without a grenade launcher.
  Bare,
  /// Of a gun with a launcher under its barrel, held by the gun's own grip.
  WithLauncher,
  /// Of the launcher, held to fire it.
  Launcher,
}

impl WeaponHudLook {
  /// Returns the name of the hud of this look, for the hud section of the definition name `hud`.
  pub(crate) fn get_name(self, hud: &str) -> String {
    match self {
      Self::Bare => String::from(hud),
      Self::WithLauncher => format!("{hud}_with_launcher"),
      Self::Launcher => format!("{hud}_launcher"),
    }
  }
}
