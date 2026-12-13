/// The shelf an item section is listed on, as OpenXRay's spawner sorts sections (`object_factory_spawner.h`): by the
/// section's `kind`, then its `weapon_class`, then its `class`. A section none of them place is `Other` here, listed
/// rather than dropped.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum GameItemCategory {
  Artefacts,
  ArtefactContainers,
  Food,
  Drink,
  Medicine,
  Devices,
  Tools,
  Repair,
  Parts,
  Miscellaneous,
  Notes,
  Quest,
  Upgrades,
  Helmets,
  Attachments,
  OutfitsLight,
  OutfitsMedium,
  OutfitsHeavy,
  Ammo,
  Melee,
  Pistols,
  Shotguns,
  Smg,
  Rifles,
  SniperRifles,
  Explosives,
  WeaponsMiscellaneous,
  Other,
}

impl GameItemCategory {
  /// Every category, in listing order.
  pub(crate) const ALL: [Self; 28] = [
    Self::Artefacts,
    Self::ArtefactContainers,
    Self::Food,
    Self::Drink,
    Self::Medicine,
    Self::Devices,
    Self::Tools,
    Self::Repair,
    Self::Parts,
    Self::Miscellaneous,
    Self::Notes,
    Self::Quest,
    Self::Upgrades,
    Self::Helmets,
    Self::Attachments,
    Self::OutfitsLight,
    Self::OutfitsMedium,
    Self::OutfitsHeavy,
    Self::Ammo,
    Self::Melee,
    Self::Pistols,
    Self::Shotguns,
    Self::Smg,
    Self::Rifles,
    Self::SniperRifles,
    Self::Explosives,
    Self::WeaponsMiscellaneous,
    Self::Other,
  ];

  /// The category of a section by its `kind`, `weapon_class` and `class`, the first that names one deciding.
  pub(crate) fn detect(kind: Option<&str>, weapon_class: Option<&str>, class: &str) -> Self {
    kind
      .and_then(Self::of_kind)
      .or_else(|| weapon_class.and_then(Self::of_weapon_class))
      .or_else(|| Self::of_class(class))
      .unwrap_or(Self::Other)
  }

  /// The title it is listed under.
  pub(crate) fn get_title(self) -> &'static str {
    match self {
      Self::Artefacts => "Artefacts",
      Self::ArtefactContainers => "Artefact containers",
      Self::Food => "Food",
      Self::Drink => "Drink",
      Self::Medicine => "Medicine",
      Self::Devices => "Devices",
      Self::Tools => "Tools",
      Self::Repair => "Repair",
      Self::Parts => "Parts",
      Self::Miscellaneous => "Miscellaneous",
      Self::Notes => "Notes",
      Self::Quest => "Quest",
      Self::Upgrades => "Upgrades",
      Self::Helmets => "Helmets",
      Self::Attachments => "Attachments",
      Self::OutfitsLight => "Outfits (light)",
      Self::OutfitsMedium => "Outfits (medium)",
      Self::OutfitsHeavy => "Outfits (heavy)",
      Self::Ammo => "Ammo",
      Self::Melee => "Melee",
      Self::Pistols => "Pistols",
      Self::Shotguns => "Shotguns",
      Self::Smg => "SMG",
      Self::Rifles => "Rifles",
      Self::SniperRifles => "Sniper rifles",
      Self::Explosives => "Explosives",
      Self::WeaponsMiscellaneous => "Weapons (misc.)",
      Self::Other => "Other",
    }
  }

  /// Whether it is a weapon's or ammo's, where a variant section (`parent_section` naming another) is left out.
  pub(crate) fn is_weapon(self) -> bool {
    matches!(
      self,
      Self::Ammo
        | Self::Melee
        | Self::Pistols
        | Self::Shotguns
        | Self::Smg
        | Self::Rifles
        | Self::SniperRifles
        | Self::Explosives
    )
  }

  /// `kind_to_spawn_category`: Anomaly's `kind` key.
  fn of_kind(kind: &str) -> Option<Self> {
    match kind.trim() {
      "i_arty" | "i_arty_junk" => Some(Self::Artefacts),
      "i_arty_cont" => Some(Self::ArtefactContainers),
      "i_food" | "i_mutant_raw" | "i_mutant_cooked" => Some(Self::Food),
      "i_drink" => Some(Self::Drink),
      "i_medical" => Some(Self::Medicine),
      "i_device" => Some(Self::Devices),
      "i_kit" | "i_tool" => Some(Self::Tools),
      "i_repair" => Some(Self::Repair),
      "i_part" => Some(Self::Parts),
      "i_mutant_part" | "i_misc" => Some(Self::Miscellaneous),
      "i_letter" => Some(Self::Notes),
      "i_quest" => Some(Self::Quest),
      "i_upgrade" => Some(Self::Upgrades),
      "o_helmet" => Some(Self::Helmets),
      "i_mutant_belt" | "i_attach" | "i_backpack" => Some(Self::Attachments),
      "o_light" => Some(Self::OutfitsLight),
      "o_medium" | "o_sci" => Some(Self::OutfitsMedium),
      "o_heavy" => Some(Self::OutfitsHeavy),
      "w_ammo" => Some(Self::Ammo),
      "w_melee" => Some(Self::Melee),
      "w_pistol" => Some(Self::Pistols),
      "w_shotgun" => Some(Self::Shotguns),
      "w_smg" => Some(Self::Smg),
      "w_rifle" => Some(Self::Rifles),
      "w_sniper" => Some(Self::SniperRifles),
      "w_explosive" => Some(Self::Explosives),
      "w_misc" => Some(Self::WeaponsMiscellaneous),
      _ => None,
    }
  }

  /// `weapon_class_to_spawn_category`.
  fn of_weapon_class(weapon_class: &str) -> Option<Self> {
    match weapon_class.trim() {
      "shotgun" => Some(Self::Shotguns),
      "assault_rifle" | "heavy_weapon" => Some(Self::Rifles),
      "sniper_rifle" => Some(Self::SniperRifles),
      _ => None,
    }
  }

  /// `clsid_to_spawn_category`, by the `class` key in the engine's and the scripts' spellings alike.
  fn of_class(class: &str) -> Option<Self> {
    match class.trim() {
      "ARTEFACT" | "SCRPTART" => Some(Self::Artefacts),
      "II_FOOD" | "S_FOOD" => Some(Self::Food),
      "II_BOTTL" => Some(Self::Drink),
      "II_MEDKI" | "II_BANDG" | "II_ANTIR" | "S_MEDKI" => Some(Self::Medicine),
      "D_SIMDET" | "D_ADVANC" | "D_ELITE" | "DET_SIMP" | "DET_ADVA" | "DET_ELIT" | "DET_SCIE" => Some(Self::Devices),
      "II_ATTCH" | "D_PDA" | "S_PDA" | "D_TORCH" | "TORCH_S" | "D_FLARE" | "II_BTTCH" | "EQ_PATCH" => {
        Some(Self::Miscellaneous)
      }
      "II_DOC" => Some(Self::Notes),
      "E_HLMET" => Some(Self::Helmets),
      "EQU_SMPL" => Some(Self::OutfitsLight),
      "EQU_SCIE" | "EQU_STLK" | "E_STLK" => Some(Self::OutfitsMedium),
      "EQU_MLTR" | "EQU_EXO" => Some(Self::OutfitsHeavy),
      "AMMO" | "AMMO_S" | "A_VOG25" | "A_OG7B" | "A_M209" | "S_VOG25" | "S_OG7B" | "S_M209" => Some(Self::Ammo),
      "W_KNIFE" | "WP_KNIFE" => Some(Self::Melee),
      "W_HPSA" | "W_PM" | "W_FORT" | "W_WALTHR" | "W_USP45" | "WP_HPSA" | "WP_PM" | "WP_USP45" | "WP_WALTH" => {
        Some(Self::Pistols)
      }
      "W_SHOTGN" | "W_ASHTG" | "W_BM16" | "WP_SHOTG" | "WP_ASHTG" | "WP_BM16" => Some(Self::Shotguns),
      "W_FN2000" | "W_AK74" | "W_LR300" | "W_MAGAZ" | "W_MAGAWG" | "W_VAL" | "W_VINT" | "W_GROZA" | "WP_GROZA"
      | "WP_AK74" | "WP_LR300" | "WP_MAGAZ" | "WP_VAL" | "WP_VINT" => Some(Self::Rifles),
      "W_SVD" | "W_SVU" | "WP_SVD" | "WP_SVU" => Some(Self::SniperRifles),
      "W_RPG7" | "W_RG6" | "G_F1" | "G_RGD5" | "WP_RG6" | "WP_RPG7" | "G_F1_S" | "G_RGD5_S" => Some(Self::Explosives),
      "W_BINOC" | "W_SCOPE" | "W_SILENC" | "W_GLAUNC" | "II_BOLT" | "W_STMGUN" | "WP_SCOPE" | "WP_SILEN"
      | "WP_GLAUN" | "WP_BINOC" => Some(Self::WeaponsMiscellaneous),
      _ => None,
    }
  }
}
