use serde::{Deserialize, Serialize};

/// Icon that a helper draws at a point with a constant size on screen.
///
/// It is a cell of the atlas `assets/helpers/icons.png`, made from the Material icon that [`RENDER_HELPER_ICONS`]
/// names.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderHelperIcon {
  Light,
  Sound,
  Particles,
  ActorStart,
  Stalker,
  Creature,
  Trader,
  Squad,
  SmartCover,
  PatrolPoint,
  GraphPoint,
  RespawnPoint,
  /// Spawn point known only by its section, before any game config is read.
  SpawnPoint,
}

/// Helper icon and the `@mui/icons-material` module name of the Material icon it is made from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderHelperIconEntry {
  pub icon: RenderHelperIcon,
  pub material: &'static str,
}

/// Every helper icon in atlas order, row by row and left to right.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_HELPER_ICONS: &[RenderHelperIconEntry] = &[
  RenderHelperIconEntry::new(RenderHelperIcon::Light, "Lightbulb"),
  RenderHelperIconEntry::new(RenderHelperIcon::Sound, "VolumeUp"),
  RenderHelperIconEntry::new(RenderHelperIcon::Particles, "AutoAwesome"),
  RenderHelperIconEntry::new(RenderHelperIcon::ActorStart, "Flag"),
  RenderHelperIconEntry::new(RenderHelperIcon::Stalker, "Person"),
  RenderHelperIconEntry::new(RenderHelperIcon::Creature, "Pets"),
  RenderHelperIconEntry::new(RenderHelperIcon::Trader, "Storefront"),
  RenderHelperIconEntry::new(RenderHelperIcon::Squad, "Groups"),
  RenderHelperIconEntry::new(RenderHelperIcon::SmartCover, "Shield"),
  RenderHelperIconEntry::new(RenderHelperIcon::PatrolPoint, "Place"),
  RenderHelperIconEntry::new(RenderHelperIcon::GraphPoint, "Hub"),
  RenderHelperIconEntry::new(RenderHelperIcon::RespawnPoint, "RestartAlt"),
  RenderHelperIconEntry::new(RenderHelperIcon::SpawnPoint, "MyLocation"),
];

impl RenderHelperIconEntry {
  const fn new(icon: RenderHelperIcon, material: &'static str) -> Self {
    Self { icon, material }
  }
}

impl RenderHelperIcon {
  /// Returns the icon's cell in the atlas, its position in [`RENDER_HELPER_ICONS`].
  pub fn get_index(self) -> u32 {
    RENDER_HELPER_ICONS
      .iter()
      .position(|entry| entry.icon == self)
      .unwrap_or(0) as u32
  }

  /// Returns the `@mui/icons-material` module name of the icon it is made from.
  pub fn get_material_name(self) -> &'static str {
    RENDER_HELPER_ICONS[self.get_index() as usize].material
  }

  /// Returns the serialized name, in camel case.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Light => "light",
      Self::Sound => "sound",
      Self::Particles => "particles",
      Self::ActorStart => "actorStart",
      Self::Stalker => "stalker",
      Self::Creature => "creature",
      Self::Trader => "trader",
      Self::Squad => "squad",
      Self::SmartCover => "smartCover",
      Self::PatrolPoint => "patrolPoint",
      Self::GraphPoint => "graphPoint",
      Self::RespawnPoint => "respawnPoint",
      Self::SpawnPoint => "spawnPoint",
    }
  }

  /// Returns the file name of the exported picture, in kebab case.
  pub fn get_picture_file(self) -> String {
    let mut file: String = String::new();

    for letter in self.get_name().chars() {
      if letter.is_ascii_uppercase() {
        file.push('-');
      }

      file.push(letter.to_ascii_lowercase());
    }

    file + ".svg"
  }
}
