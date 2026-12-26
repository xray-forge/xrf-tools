use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_definition::DefinitionWriter;
use xrf_game_inventory::ItemDefinition;
use xrf_item::{ItemCategory, ItemCells, ItemIcon, ItemIconRender, ItemIconSheet};
use xrf_ltx::{Ltx, Section};
use xrf_spawn::{AlifeClass, ClsId};

use crate::consumable::consumable_effect::ConsumableEffect;
use crate::consumable::consumable_import::ConsumableImport;
use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::item::item_file::ItemFile;

/// One item section being read, as `CInventoryItem::Load`, the equipment classes' loads and the inventory's screens
/// read it.
pub(crate) struct ItemImport<'a> {
  name: &'a str,
  section: &'a Section,
  class: ClsId,
  category: ItemCategory,
  /// The slot it fits, numbered from 1.
  slot: Option<u8>,
}

impl<'a> ItemImport<'a> {
  /// The slots, numbered from 1, of worn gear with no class of its own.
  const HELMET_SLOT: u8 = 12;
  const BACKPACK_SLOT: u8 = 13;

  /// The least share of stamina worn gear leaves, `EPS` in `CCustomOutfit::Load`.
  const LEAST_POWER_LOSS: f32 = 0.0001;

  /// Reads every section of `system` whose class makes an inventory item, in its order, a file for each sort of class
  /// it has any of.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back from a file as it is.
  pub(crate) fn read_all(system: &'a Ltx, notes: &mut Vec<DefinitionImportNote>) -> Vec<DefinitionText> {
    let mut texts: BTreeMap<ItemFile, DefinitionText> = BTreeMap::new();
    let mut names: BTreeSet<String> = BTreeSet::new();

    for (name, section) in system {
      let Some(class) = section
        .get("class")
        .and_then(ClsId::from_class_name)
        .filter(|class| AlifeClass::from_cls_id(class).is_inventory_item())
      else {
        continue;
      };

      if !names.insert(DefinitionText::get_name(name)) {
        notes.push(DefinitionImportNote::of_section(
          name,
          "is written as an item before it is, so it is defined as that one",
        ));

        continue;
      }

      let file: ItemFile = ItemFile::of_class(&class);
      let text: &mut DefinitionText = texts
        .entry(file)
        .or_insert_with(|| DefinitionText::new(file.get_path()));
      let is_eatable: bool = class == ClsId::SFood;
      let mut item: DefinitionWriter = DefinitionWriter::new::<ItemDefinition>();

      Self {
        name,
        section,
        class,
        category: ItemCategory::of_section(section),
        slot: Self::read_slot(name, section, notes),
      }
      .write(&mut item, notes);

      let effects: Vec<ConsumableEffect> = if is_eatable {
        ConsumableImport { name, section, notes }.write(&mut item)
      } else {
        Vec::new()
      };

      text.push(&DefinitionText::get_name(name), &item.finish());

      for effect in effects {
        text.push(effect.get_name(), &effect.write());
      }
    }

    texts.into_values().collect()
  }

  /// Writes the item to `item`, but for what using it does.
  fn write(&self, item: &mut DefinitionWriter, notes: &mut Vec<DefinitionImportNote>) {
    let is_belt: bool = self.is_set("belt", false);

    item.write("class", self.class.get_class_name());
    item.write("category", self.category.get_key());
    self.write_text(item, "name", "inv_name");
    self.write_text(item, "description", "description");
    item.write("is_listed", self.is_listed());
    self.write_text(item, "visual", "visual");
    item.write("weight", self.get_number("inv_weight"));
    item.write("cost", self.get_whole("cost"));

    if let Some(slot) = self.slot {
      item.write("slot", slot);
    }

    item.write("is_belt", is_belt);

    // Read by the engine only for an item with somewhere else to go.
    item.write(
      "is_ruck_default",
      (self.slot.is_none() && !is_belt) || self.is_set("default_to_ruck", true),
    );

    for (field, key, default) in [
      ("can_take", "can_take", true),
      ("can_trade", "can_trade", true),
      ("is_quest", "quest_item", false),
    ] {
      item.write(field, self.is_set(key, default));
    }

    if AlifeClass::from_cls_id(&self.class) == AlifeClass::CseAlifeItemAmmo {
      self.write_box_size(item, notes);
    }

    self.write_gear(item);
    self.write_picture(item);
  }

  /// Writes the rounds in a full box, which the game refuses ammo without: one where the section gives none.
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

  /// Writes what the item gives while worn or on the belt, by the keys its class or slot reads.
  fn write_gear(&self, item: &mut DefinitionWriter) {
    let alife_class: AlifeClass = AlifeClass::from_cls_id(&self.class);
    let is_outfit: bool = alife_class == AlifeClass::CseAlifeItemCustomOutfit;
    let is_artefact: bool = alife_class == AlifeClass::CseAlifeItemArtefact;
    let is_backpack: bool = !is_artefact && self.slot == Some(Self::BACKPACK_SLOT);
    let is_helmet: bool = !is_artefact && self.slot == Some(Self::HELMET_SLOT);

    if is_outfit || is_backpack || is_artefact {
      self.write_number(item, "gear.carry_weight", "additional_inventory_weight");
    }

    if is_outfit || is_backpack {
      self.write_number(item, "gear.npc_carry_weight", "additional_inventory_weight2");
    }

    if is_outfit || is_backpack || is_helmet {
      let power_loss: f32 = self.section.get_f32("power_loss").unwrap_or(1.0);

      item.write("gear.power_loss", power_loss.clamp(Self::LEAST_POWER_LOSS, 1.0));
    }

    if is_outfit {
      item.write("gear.belt_width", self.get_whole("artefact_count"));

      for (field, key) in [
        ("gear.is_helmet_allowed", "helmet_avaliable"),
        ("gear.is_backpack_allowed", "backpack_avaliable"),
      ] {
        item.write(field, self.is_set(key, true));
      }
    }
  }

  /// Writes the cells it takes and where its picture comes from; nothing for a section that takes no cell or says it
  /// has no icon.
  fn write_picture(&self, item: &mut DefinitionWriter) {
    let Some(cells) = ItemCells::read(self.section).filter(|_| ItemIcon::read_claim(self.section) != Some(false))
    else {
      return;
    };

    item.write("picture.columns", cells.columns);
    item.write("picture.rows", cells.rows);
    self.write_text(item, "picture.texture", "inv_icon");

    if let Some(sheet) = ItemIconSheet::read_cells(self.section) {
      item.write("picture.sheet.column", sheet.x);
      item.write("picture.sheet.row", sheet.y);
    }

    match ItemIconRender::read(self.section) {
      ItemIconRender::Category => {}
      ItemIconRender::Never => item.write("picture.is_model_drawn", false),
      ItemIconRender::Section { name } => item.write("picture.model_look", name),
    }

    if let Some(color) = ConfigVector::read(self.section, "trail_light_color") {
      item.write("picture.light_color", color);
    }
  }

  /// Returns whether lists offer the item: the SDK's spawn list does (`$spawn`), which a template lacks, and it is no
  /// weapon or ammo varying another section.
  fn is_listed(&self) -> bool {
    let is_variant: bool = self.category.is_weapon()
      && self
        .section
        .get("parent_section")
        .is_some_and(|parent| parent.trim() != self.name);

    self.section.get("$spawn").is_some() && !is_variant
  }

  /// Returns the slot the section numbers from 0, -1 for none, as the game numbers it, from 1.
  fn read_slot(name: &str, section: &Section, notes: &mut Vec<DefinitionImportNote>) -> Option<u8> {
    let slot: f32 = section.get_f32("slot").unwrap_or(-1.0).trunc();

    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a whole number within a byte"
    )]
    if (0.0..f32::from(u8::MAX)).contains(&slot) {
      return Some(slot as u8 + 1);
    }

    if slot != -1.0 {
      notes.push(DefinitionImportNote::of_key(
        name,
        "slot",
        format!("{slot} is no slot, so it is written with none"),
      ));
    }

    None
  }

  /// Writes the text of `key` as `field`; nothing where it is missing or empty.
  fn write_text(&self, item: &mut DefinitionWriter, field: &str, key: &str) {
    if let Some(value) = self.section.get(key).map(str::trim).filter(|value| !value.is_empty()) {
      item.write(field, value);
    }
  }

  /// Writes the number of `key` as `field`, 0 where it is missing.
  fn write_number(&self, item: &mut DefinitionWriter, field: &str, key: &str) {
    item.write(field, self.get_number(key));
  }

  fn is_set(&self, key: &str, default: bool) -> bool {
    self.section.get_bool(key).unwrap_or(default)
  }

  fn get_number(&self, key: &str) -> f32 {
    self.section.get_f32(key).unwrap_or(0.0)
  }

  /// Returns `key` as a whole number from 0, its fraction left off.
  #[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a number out of range is held to its end"
  )]
  fn get_whole(&self, key: &str) -> u32 {
    self.get_number(key) as u32
  }
}
