use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::XrfResult;
use xrf_item::{ItemCategory, ItemCells, ItemIcon, ItemIconRender, ItemIconSheet};
use xrf_ltx::{Ltx, Section};
use xrf_spawn::{AlifeClass, ClsId};

use crate::consumable::consumable_import::ConsumableImport;
use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::item::item_file::ItemFile;
use crate::weapon::config_vector::ConfigVector;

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
  pub(crate) fn read_all(
    system: &'a Ltx,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> XrfResult<Vec<DefinitionImportFile>> {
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

      let text: &mut DefinitionText = texts.entry(ItemFile::of_class(&class)).or_default();
      let is_eatable: bool = class == ClsId::SFood;

      Self {
        name,
        section,
        class,
        category: ItemCategory::of_section(section),
        slot: Self::read_slot(name, section, notes),
      }
      .write(text, notes);

      if is_eatable {
        ConsumableImport { name, section, notes }.write(text);
      }
    }

    texts
      .into_iter()
      .map(|(file, text)| text.into_file(file.get_path()))
      .collect()
  }

  /// Writes the item, leaving out what stands at the game's default.
  fn write(&self, text: &mut DefinitionText, notes: &mut Vec<DefinitionImportNote>) {
    let is_belt: bool = self.is_set("belt", false);

    text.push_header(&format!("item.{}", DefinitionText::get_name(self.name)));
    text.push_field("class", self.class.get_class_name());

    if self.category != ItemCategory::Other {
      text.push_field("category", self.category.get_key());
    }

    self.write_text(text, "name", "inv_name");
    self.write_text(text, "description", "description");

    if !self.is_listed() {
      text.push_field("is_listed", false);
    }

    self.write_text(text, "visual", "visual");
    text.push_field("weight", self.get_number("inv_weight"));
    text.push_field("cost", self.get_whole("cost"));

    if let Some(slot) = self.slot {
      text.push_field("slot", slot);
    }

    if is_belt {
      text.push_field("is_belt", true);
    }

    // Read by the engine only for an item with somewhere else to go.
    if (self.slot.is_some() || is_belt) && !self.is_set("default_to_ruck", true) {
      text.push_field("is_ruck_default", false);
    }

    for (field, key, default) in [
      ("can_take", "can_take", true),
      ("can_trade", "can_trade", true),
      ("is_quest", "quest_item", false),
    ] {
      if self.is_set(key, default) != default {
        text.push_field(field, !default);
      }
    }

    if AlifeClass::from_cls_id(&self.class) == AlifeClass::CseAlifeItemAmmo {
      self.write_box_size(text, notes);
    }

    self.write_gear(text);
    self.write_picture(text);
  }

  /// Writes the rounds in a full box, which the game refuses ammo without: one where the section gives none.
  fn write_box_size(&self, text: &mut DefinitionText, notes: &mut Vec<DefinitionImportNote>) {
    let size: u32 = self.get_whole("box_size");

    if size == 0 {
      notes.push(DefinitionImportNote {
        section: String::from(self.name),
        key: Some(String::from("box_size")),
        message: String::from("gives a box no rounds, so it is written with one"),
      });
    }

    text.push_field("box_size", size.clamp(1, u32::from(u16::MAX)));
  }

  /// Writes what the item gives while worn or on the belt, by the keys its class or slot reads.
  fn write_gear(&self, text: &mut DefinitionText) {
    let alife_class: AlifeClass = AlifeClass::from_cls_id(&self.class);
    let is_outfit: bool = alife_class == AlifeClass::CseAlifeItemCustomOutfit;
    let is_artefact: bool = alife_class == AlifeClass::CseAlifeItemArtefact;
    let is_backpack: bool = !is_artefact && self.slot == Some(Self::BACKPACK_SLOT);
    let is_helmet: bool = !is_artefact && self.slot == Some(Self::HELMET_SLOT);

    if is_outfit || is_backpack || is_artefact {
      self.write_number(text, "gear.carry_weight", "additional_inventory_weight");
    }

    if is_outfit || is_backpack {
      self.write_number(text, "gear.npc_carry_weight", "additional_inventory_weight2");
    }

    if (is_outfit || is_backpack || is_helmet)
      && let Some(power_loss) = self.section.get_f32("power_loss")
      && power_loss < 1.0
    {
      text.push_field("gear.power_loss", power_loss.max(Self::LEAST_POWER_LOSS));
    }

    if is_outfit {
      let belt_width: u32 = self.get_whole("artefact_count");

      if belt_width > 0 {
        text.push_field("gear.belt_width", belt_width);
      }

      for (field, key) in [
        ("gear.is_helmet_allowed", "helmet_avaliable"),
        ("gear.is_backpack_allowed", "backpack_avaliable"),
      ] {
        if !self.is_set(key, true) {
          text.push_field(field, false);
        }
      }
    }
  }

  /// Writes the cells it takes and where its picture comes from; nothing for a section that takes no cell or says it
  /// has no icon.
  fn write_picture(&self, text: &mut DefinitionText) {
    let Some(cells) = ItemCells::read(self.section).filter(|_| ItemIcon::read_claim(self.section) != Some(false))
    else {
      return;
    };

    text.push_field("picture.columns", cells.columns);
    text.push_field("picture.rows", cells.rows);
    self.write_text(text, "picture.texture", "inv_icon");

    if let Some(sheet) = ItemIconSheet::read_cells(self.section) {
      text.push_field("picture.sheet.column", sheet.x);
      text.push_field("picture.sheet.row", sheet.y);
    }

    match ItemIconRender::read(self.section) {
      ItemIconRender::Category => {}
      ItemIconRender::Never => text.push_field("picture.is_model_drawn", false),
      ItemIconRender::Section { name } => text.push_field("picture.model_look", name),
    }

    if let Some(color) = ConfigVector::read(self.section, "trail_light_color") {
      text.push_field("picture.light_color", color);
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
      notes.push(DefinitionImportNote {
        section: String::from(name),
        key: Some(String::from("slot")),
        message: format!("{slot} is no slot, so it is written with none"),
      });
    }

    None
  }

  /// Writes the text of `key` as `field`; nothing where it is missing or empty.
  fn write_text(&self, text: &mut DefinitionText, field: &str, key: &str) {
    if let Some(value) = self.section.get(key).map(str::trim).filter(|value| !value.is_empty()) {
      text.push_field(field, value);
    }
  }

  /// Writes the number of `key` as `field`; nothing where it is 0.
  fn write_number(&self, text: &mut DefinitionText, field: &str, key: &str) {
    let value: f32 = self.get_number(key);

    if value != 0.0 {
      text.push_field(field, value);
    }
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
