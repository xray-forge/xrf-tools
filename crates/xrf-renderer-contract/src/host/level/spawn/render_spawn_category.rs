/// Category of a spawned object by the class its spawn stores, which a view can show or hide.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RenderSpawnCategory {
  /// Physics objects, breakables, inventory boxes and vehicles.
  Props,
  /// Every inventory item except weapons.
  Items,
  /// Firearms and grenades.
  Weapons,
  Lamps,
}

impl RenderSpawnCategory {
  pub const ALL: [Self; 4] = [Self::Props, Self::Items, Self::Weapons, Self::Lamps];
}
