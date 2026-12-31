use xray_gamemtl::GameMtlVersion;
use xrf_collections::BTreeMap;
use xrf_game_attributes::ModifierOperation;
use xrf_game_contract::ItemType;
use xrf_game_definition::{DefinitionChoice, DefinitionWriter};
use xrf_game_inventory::ItemDefinition;
use xrf_item::{ItemCategory, ItemCells, ItemIcon, ItemIconRender, ItemIconSheet};
use xrf_weapon::WeaponAddonKind;

use crate::consumable::consumable_effect::ConsumableEffect;
use crate::consumable::consumable_import::ConsumableImport;
use crate::damage::explosion_import::ExplosionImport;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_section::ObjectSection;
use crate::import::object_sections::ObjectSections;
use crate::item::hit_absorption_import::HitAbsorptionImport;
use crate::item::item_file::ItemFile;
use crate::item::item_type_import::ItemTypeImport;
use crate::slot::slot_import::SlotImport;
use crate::slot::xray_slot::XraySlot;
use crate::weapon::firearm_class::FirearmClass;
use crate::weapon::projectile_import::ProjectileImport;
use crate::weapon::weapon_attachment_import::WeaponAttachmentImport;
use crate::weapon::weapon_mount_import::WeaponMountImport;

/// Import of one item section, read as `CInventoryItem::Load`, the equipment classes and the inventory screens do.
pub(crate) struct ItemImport<'a> {
  name: &'a str,
  /// Name of the item's definition.
  definition_name: &'a str,
  section: ConfigSection<'a>,
  r#type: ItemType,
  /// Whether its model shows a rocket while it is loaded.
  is_rocket_launcher: bool,
  category: ItemCategory,
  /// Slot the item fits, numbered from 1.
  slot: Option<u8>,
  /// Protections that an artefact gives, each by its attribute with its amount.
  protections: Vec<(String, f32)>,
  /// Slots that the tree's items fit.
  slots: &'a SlotImport,
  /// Attachments of the tree's guns.
  mounts: &'a WeaponMountImport,
}

impl<'a> ItemImport<'a> {
  /// Bone of a rocket launcher's model that is its rocket (`CWeaponRPG7::UpdateMissileVisibility`).
  const ROCKET_NODE: &'static str = "grenade";

  /// Keys of an artefact's light in the world, which its viewers read of the config itself.
  const LIGHT_KEYS: [&'static str; 3] = ["idle_light_shadow", "lights_enabled", "trail_light_range"];

  /// Key of the weight that worn gear or an artefact adds for the actor (`CActor::get_additional_weight`).
  const ACTOR_WEIGHT: &'static str = "additional_inventory_weight";

  /// Key of the stamina that worn gear or an artefact restores.
  const POWER_RESTORE: &'static str = "power_restore_speed";

  /// Attributes that worn gear and artefacts modify, each with the key of the number it adds. The rates are a game
  /// second's (`CActor::UpdateArtefactsOnBeltAndOutfit`).
  const MODIFIER_KEYS: [(&'static str, &'static str); 6] = [
    ("carry_weight", Self::ACTOR_WEIGHT),
    ("health_restore", "health_restore_speed"),
    ("wounds_healing", "bleeding_restore_speed"),
    ("power_restore", Self::POWER_RESTORE),
    ("satiety_restore", "satiety_restore_speed"),
    ("radiation_gain", "radiation_restore_speed"),
  ];

  /// Key of the weight that an outfit adds for a stalker wearing it (`CInventoryOwner::MaxCarryWeight`).
  const STALKER_WEIGHT: &'static str = "additional_inventory_weight2";

  /// Most artefacts that an outfit has places for, whatever its section says (`CCustomOutfit::Load`).
  const MOST_ARTEFACTS: u32 = 5;

  /// Smallest share of stamina worn gear leaves, `EPS` in `CCustomOutfit::Load`.
  const LEAST_POWER_LOSS: f32 = 0.0001;

  /// Reads every item of `items`, of a tree of `game` with `slots` and `mounts`, into one file for each group of types,
  /// and adds each to `references`.
  pub(crate) fn read_all(
    config: &'a ConfigReader<'a>,
    items: &'a ObjectSections<'a>,
    slots: &'a SlotImport,
    mounts: &'a WeaponMountImport,
    game: Option<GameMtlVersion>,
    references: &mut ImportedReferences,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Vec<DefinitionText> {
    let mut texts: BTreeMap<ItemFile, DefinitionText> = BTreeMap::new();

    for ObjectSection {
      name,
      definition_name,
      section,
      class,
      alife_class: _,
    } in items.iter()
    {
      let r#type: ItemType = ItemTypeImport::read(class);
      let section: ConfigSection<'_> = *section;

      section.skip(&ExplosionImport::KEYS);

      if matches!(r#type, ItemType::Grenade | ItemType::Bolt) {
        section.skip(&ProjectileImport::KEYS);
      }

      if r#type == ItemType::Artefact {
        section.skip(&Self::LIGHT_KEYS);
      }

      let file: ItemFile = ItemFile::of_type(r#type);
      let text: &mut DefinitionText = texts
        .entry(file)
        .or_insert_with(|| DefinitionText::new(file.get_path()));
      let mut item: DefinitionWriter = DefinitionWriter::new::<ItemDefinition>();

      Self {
        name,
        definition_name,
        section,
        r#type,
        is_rocket_launcher: FirearmClass::of_cls_id(class) == Some(FirearmClass::RocketLauncher),
        category: ItemCategory::of_section(&section),
        slot: Self::read_slot(name, section, notes),
        protections: if r#type == ItemType::Artefact {
          HitAbsorptionImport::read(config, name, section, game, notes)
        } else {
          Vec::new()
        },
        slots,
        mounts,
      }
      .write(&mut item, notes);

      let effects: Vec<ConsumableEffect> = if r#type == ItemType::Consumable {
        ConsumableImport {
          name,
          section,
          sounds: &mut references.sounds,
          notes,
        }
        .write(&mut item)
      } else {
        Vec::new()
      };

      references.add(definition_name, "item", definition_name);
      text.push(definition_name, &item.finish());

      for effect in effects {
        text.push(effect.get_name(), &effect.write());
      }
    }

    texts.into_values().collect()
  }

  /// Writes every field of the item except its usage.
  fn write(&self, item: &mut DefinitionWriter, notes: &mut Vec<DefinitionImportNote>) {
    let equip_types: Vec<&str> = self
      .slots
      .list_equip_types(self.slot, SlotImport::is_on_belt(self.section), self.r#type)
      .into_iter()
      .chain(self.mounts.list_equip_types(self.definition_name))
      .collect();

    item.write("type", self.r#type.get_name());
    item.write("category", self.category.get_key());
    self.write_text(item, "name", "inv_name");
    self.write_text(item, "description", "description");
    item.write("is_listed", self.is_listed());
    self.write_text(item, "visual", "visual");
    item.write("weight", self.get_number("inv_weight"));
    item.write("cost", self.get_whole("cost"));

    if !equip_types.is_empty() {
      item.write("equip_types", equip_types.join(", "));
    }

    for (field, key, default) in [
      ("can_take", "can_take", true),
      ("can_trade", "can_trade", true),
      ("is_quest", "quest_item", false),
    ] {
      item.write(field, self.is_set(key, default));
    }

    if self.r#type == ItemType::Ammo {
      self.write_box_size(item, notes);
    }

    self.mounts.write_gun(item, self.definition_name);

    if self.is_rocket_launcher {
      item.write("loaded_nodes", Self::ROCKET_NODE);
    }

    self.write_gear(item, notes);
    self.write_picture(item);
  }

  /// Writes the rounds in a full box, with a note and one round when the section gives none, since the game refuses
  /// ammo without them.
  fn write_box_size(&self, item: &mut DefinitionWriter, notes: &mut Vec<DefinitionImportNote>) {
    let size: u32 = self.get_whole("box_size");

    if size == 0 {
      notes.push(DefinitionImportNote::of_key(
        self.name,
        "box_size",
        "gives a box no rounds, so it is written with one",
      ));
    }

    item.write("box_size", size.clamp(1, u32::from(u16::MAX)));
  }

  /// Writes the bonuses of worn gear and artefacts, and what a silencer multiplies of its gun, from the keys X-Ray
  /// reads for the item's class or slot.
  fn write_gear(&self, item: &mut DefinitionWriter, notes: &mut Vec<DefinitionImportNote>) {
    let is_outfit: bool = self.r#type == ItemType::Outfit;
    let is_artefact: bool = self.r#type == ItemType::Artefact;
    let is_backpack: bool = !is_artefact && self.slot == Some(XraySlot::BACKPACK);
    let is_helmet: bool = self.r#type == ItemType::Helmet && self.slot == Some(XraySlot::HELMET);

    // X-Ray's helmet adds no weight, and its backpack has no other rate than stamina's.
    if is_outfit || is_artefact {
      self.write_gear_modifiers(item, |_| true);
    } else if is_backpack {
      self.write_gear_modifiers(item, |key| [Self::ACTOR_WEIGHT, Self::POWER_RESTORE].contains(&key));
    } else if is_helmet {
      self.write_gear_modifiers(item, |key| key != Self::ACTOR_WEIGHT);
    }

    if self
      .mounts
      .is_attachment(self.definition_name, WeaponAddonKind::Silencer)
    {
      for (index, (attribute, factor)) in WeaponAttachmentImport::read_factors(self.section)
        .into_iter()
        .enumerate()
      {
        let field: String = format!("gear.modifiers.{}", index + 1);

        item.write(&format!("{field}.attribute"), attribute);
        item.write(&format!("{field}.operation"), ModifierOperation::Multiply.get_name());
        item.write(&format!("{field}.magnitude"), factor);
      }
    }

    if is_outfit || is_backpack {
      self.note_stalker_weight(notes);
    }

    if is_outfit || is_backpack || is_helmet {
      let power_loss: f32 = self.section.get_f32("power_loss").unwrap_or(1.0);

      item.write("gear.power_loss", power_loss.clamp(Self::LEAST_POWER_LOSS, 1.0));
    }

    if is_outfit {
      let written: u32 = self.get_whole("artefact_count");
      let artefacts: u32 = written.min(Self::MOST_ARTEFACTS);
      let mut closed: Vec<&str> = Vec::new();

      if written > artefacts {
        notes.push(DefinitionImportNote::of_key(
          self.name,
          "artefact_count",
          format!("{written} is more than an outfit can hold, so {artefacts} is written"),
        ));
      }

      if artefacts > 0 && self.slots.is_belt_granted() {
        item.write(&format!("grants.{}", XraySlot::BELT), artefacts);
      }

      for (key, slot) in [
        ("helmet_avaliable", XraySlot::HELMET),
        ("backpack_avaliable", XraySlot::BACKPACK),
      ] {
        if !self.is_set(key, true) {
          closed.extend(self.slots.find(slot).map(|slot| slot.name));
        }
      }

      if !closed.is_empty() {
        item.write("closes", closed.join(", "));
      }
    }
  }

  /// Writes what the item changes of its wearer, each as a modifier that adds its number: for the keys that `is_read`
  /// of the item's class, then the protections.
  fn write_gear_modifiers(&self, item: &mut DefinitionWriter, is_read: impl Fn(&str) -> bool) {
    let written = Self::MODIFIER_KEYS
      .into_iter()
      .filter(|(_, key)| is_read(key))
      .map(|(attribute, key)| (attribute, self.get_number(key)))
      .filter(|(_, magnitude)| *magnitude != 0.0)
      .chain(
        self
          .protections
          .iter()
          .map(|(attribute, amount)| (attribute.as_str(), *amount)),
      );

    for (index, (attribute, magnitude)) in written.enumerate() {
      let field: String = format!("gear.modifiers.{}", index + 1);

      item.write(&format!("{field}.attribute"), attribute);
      item.write(&format!("{field}.magnitude"), magnitude);
    }
  }

  /// Notes the weight that X-Ray adds for a stalker in the gear where it is not the actor's, since here every wearer
  /// gets the actor's.
  fn note_stalker_weight(&self, notes: &mut Vec<DefinitionImportNote>) {
    if self
      .section
      .get_f32(Self::STALKER_WEIGHT)
      .is_some_and(|weight| weight != self.get_number(Self::ACTOR_WEIGHT))
    {
      notes.push(DefinitionImportNote::of_key(
        self.name,
        Self::STALKER_WEIGHT,
        "is another weight for stalkers, who get that of the actor",
      ));
    }
  }

  /// Writes the inventory cells and the picture's source, or nothing for a section without cells or marked as having no
  /// icon.
  fn write_picture(&self, item: &mut DefinitionWriter) {
    let Some(cells) = ItemCells::read(&self.section).filter(|_| ItemIcon::read_claim(&self.section) != Some(false))
    else {
      return;
    };

    item.write("picture.columns", cells.columns);
    item.write("picture.rows", cells.rows);
    self.write_text(item, "picture.texture", "inv_icon");

    if let Some(sheet) = ItemIconSheet::read_cells(&self.section) {
      item.write("picture.sheet.column", sheet.x);
      item.write("picture.sheet.row", sheet.y);
    }

    match ItemIconRender::read(&self.section) {
      ItemIconRender::Category => {}
      ItemIconRender::Never => item.write("picture.is_model_drawn", false),
      ItemIconRender::Section { name } => item.write("picture.model_look", name),
    }

    if let Some(color) = ConfigVector::read(self.section, "trail_light_color") {
      item.write("picture.light_color", color);
    }
  }

  /// Returns whether lists offer the item.
  ///
  /// The item must be in the SDK's spawn list (`$spawn`), which templates are not, and must not be a weapon or ammo
  /// variant of another section.
  fn is_listed(&self) -> bool {
    let is_variant: bool = self.category.is_weapon()
      && self
        .section
        .get("parent_section")
        .is_some_and(|parent| parent.trim() != self.name);

    self.section.get("$spawn").is_some() && !is_variant
  }

  /// Returns the number of the slot, from 1. The section numbers slots from 0, with -1 for none.
  fn read_slot(name: &str, section: ConfigSection<'_>, notes: &mut Vec<DefinitionImportNote>) -> Option<u8> {
    let slot: Option<u8> = SlotImport::read_number(section);

    if slot.is_none()
      && let Some(number) = section.get_f32("slot").map(f32::trunc)
      && number != -1.0
    {
      notes.push(DefinitionImportNote::of_key(
        name,
        "slot",
        format!("{number} is no slot, so the item fits none"),
      ));
    }

    slot
  }

  /// Writes the text of `key` as `field`, or nothing when it is missing or empty.
  fn write_text(&self, item: &mut DefinitionWriter, field: &str, key: &str) {
    if let Some(value) = self.section.get(key).map(str::trim).filter(|value| !value.is_empty()) {
      item.write(field, value);
    }
  }

  fn is_set(&self, key: &str, default: bool) -> bool {
    self.section.get_bool(key).unwrap_or(default)
  }

  fn get_number(&self, key: &str) -> f32 {
    self.section.get_f32(key).unwrap_or(0.0)
  }

  /// Returns `key` as a whole number from 0, without its fraction.
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a number out of range is held to its end"
  )]
  fn get_whole(&self, key: &str) -> u32 {
    self.get_number(key) as u32
  }
}
