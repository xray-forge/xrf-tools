use xray_level::LevelLightRole;

/// One value for each light role: static colour, sky and sun.
///
/// Roles are visited in [`LevelLightRole::ALL`]'s order, in which the compilers sum light.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LightRoles<T> {
  pub rgb: T,
  pub hemi: T,
  pub sun: T,
}

impl<T> LightRoles<T> {
  /// Creates each role's value with `make`, in [`LevelLightRole::ALL`]'s order.
  pub fn from_fn(mut make: impl FnMut(LevelLightRole) -> T) -> Self {
    Self {
      rgb: make(LevelLightRole::Rgb),
      hemi: make(LevelLightRole::Hemi),
      sun: make(LevelLightRole::Sun),
    }
  }

  /// Returns the value of `role`.
  pub fn get(&self, role: LevelLightRole) -> &T {
    match role {
      LevelLightRole::Rgb => &self.rgb,
      LevelLightRole::Hemi => &self.hemi,
      LevelLightRole::Sun => &self.sun,
    }
  }

  /// Returns the value of `role` mutably.
  pub fn get_mut(&mut self, role: LevelLightRole) -> &mut T {
    match role {
      LevelLightRole::Rgb => &mut self.rgb,
      LevelLightRole::Hemi => &mut self.hemi,
      LevelLightRole::Sun => &mut self.sun,
    }
  }

  /// Returns each role's value converted by `turn`, in [`LevelLightRole::ALL`]'s order.
  pub fn map<U>(&self, mut turn: impl FnMut(LevelLightRole, &T) -> U) -> LightRoles<U> {
    LightRoles::from_fn(|role| turn(role, self.get(role)))
  }

  /// Iterates over roles and values in [`LevelLightRole::ALL`]'s order.
  pub fn iter(&self) -> impl Iterator<Item = (LevelLightRole, &T)> {
    LevelLightRole::ALL.into_iter().map(|role| (role, self.get(role)))
  }
}
