use xray_gamemtl::GameMtlVersion;
use xrf_collections::BTreeMap;
use xrf_game_contract::ItemType;
use xrf_game_definition::DefinitionWriter;
use xrf_game_inventory::{EquipTypeDefinition, SlotDefinition};
use xrf_game_state::InputActionDefinition;

use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_section::ObjectSection;
use crate::import::object_sections::ObjectSections;
use crate::item::item_type_import::ItemTypeImport;
use crate::slot::imported_slot::ImportedSlot;
use crate::slot::xray_slot::XraySlot;

/// Import of X-Ray's slots and belt as definitions, with the equip types of the items that fit them.
///
/// X-Ray numbers its slots in code and an item names one of them. Only slots that an item of the tree fits are written.
pub(crate) struct SlotImport {
  slots: Vec<ImportedSlot>,
  /// Game of the tree; `None` where nothing tells it.
  game: Option<GameMtlVersion>,
  /// Artefacts that the belt of Shadow of Chernobyl's actor holds, whatever it wears.
  fixed_belt: u32,
}

impl SlotImport {
  /// File for slots and equip types, under a tree's `definitions`.
  const PATH: &'static str = "equipment/slots.ltx";

  /// Section with the flags of the slots and the width of the belt.
  const INVENTORY: &'static str = "inventory";

  /// Belt of Shadow of Chernobyl where the section does not give one (`CInventory::CInventory`).
  const DEFAULT_BELT: u32 = 5;

  /// Reads the slots that `items` fit, of a tree of `game`.
  ///
  /// Whether a taken item goes to its slot is the item's own word in X-Ray (`default_to_ruck`), and that of the slot
  /// here. The slot fills where any of its items does, with a note for each that would not. Shadow of Chernobyl fills
  /// every slot, whatever the item says (`CInventory::Take`).
  pub(crate) fn read<'a>(
    config: &'a ConfigReader<'a>,
    items: &ObjectSections<'a>,
    game: Option<GameMtlVersion>,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Self {
    let inventory: Option<ConfigSection<'_>> = config.find(Self::INVENTORY);
    let is_first: bool = game == Some(GameMtlVersion::ShadowOfChernobyl);
    let mut slots: Vec<ImportedSlot> = Vec::new();

    for slot in XraySlot::ALL {
      let Some(mut imported) = Self::read_slot(slot, inventory, is_first) else {
        continue;
      };
      let fitting: Vec<&ObjectSection<'_>> = items
        .iter()
        .filter(|item| {
          Self::is_fitting(
            slot,
            Self::read_number(item.section),
            Self::is_on_belt(item.section),
            ItemTypeImport::read(&item.class),
          )
        })
        .collect();
      let is_in_ruck = |item: &ObjectSection<'_>| item.section.get_bool("default_to_ruck").unwrap_or(true);

      if fitting.is_empty() {
        continue;
      }

      let is_always_filled: bool = is_first && slot.number.is_some();

      imported.is_filled = is_always_filled || fitting.iter().any(|item| !is_in_ruck(item));

      if imported.is_filled && !is_always_filled {
        notes.extend(fitting.iter().filter(|item| is_in_ruck(item)).map(|item| {
          DefinitionImportNote::of_key(
            item.name,
            "default_to_ruck",
            format!(
              "keeps it out of its slot when taken, but '{}' fills with every {}, so it goes there too",
              slot.name, slot.equip_type
            ),
          )
        }));
      }

      slots.push(imported);
    }

    Self::note_unwritten(&slots, items, notes);

    Self {
      slots,
      game,
      fixed_belt: if is_first {
        inventory
          .and_then(|inventory| inventory.get_f32("max_belt"))
          .map_or(Self::DEFAULT_BELT, |width| width as u32)
      } else {
        0
      },
    }
  }

  /// Notes each slot that items name and that becomes none for them, as they are kept in the pack.
  fn note_unwritten(slots: &[ImportedSlot], items: &ObjectSections<'_>, notes: &mut Vec<DefinitionImportNote>) {
    let mut unwritten: BTreeMap<u8, Vec<&str>> = BTreeMap::new();

    for item in items.iter() {
      let number: Option<u8> = Self::read_number(item.section);
      let r#type: ItemType = ItemTypeImport::read(&item.class);

      if let Some(number) = number
        && !slots
          .iter()
          .any(|imported| Self::is_fitting(imported.slot, Some(number), false, r#type))
      {
        unwritten.entry(number).or_default().push(item.name);
      }
    }

    notes.extend(unwritten.into_iter().map(|(number, names)| {
      let count: String = match names.len() {
        1 => String::from("one item that names it is"),
        count => format!("{count} items that name it are"),
      };

      DefinitionImportNote::of_key(
        names[0],
        "slot",
        format!("slot {number}, counted from 1, becomes none here, so {count} kept in the pack"),
      )
    }));
  }

  /// Returns the slot that the item of `section` names, numbered from 1, or `None` for no slot.
  pub(crate) fn read_number(section: ConfigSection<'_>) -> Option<u8> {
    let slot: f32 = section.get_f32("slot")?.trunc();

    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a whole number within a byte"
    )]
    (0.0..f32::from(u8::MAX)).contains(&slot).then(|| slot as u8 + 1)
  }

  /// Returns whether the item of `section` may hang on the belt.
  pub(crate) fn is_on_belt(section: ConfigSection<'_>) -> bool {
    section.get_bool("belt").unwrap_or(false)
  }

  /// Returns the slot numbered `number`, or `None` for one that is not written.
  pub(crate) fn find(&self, number: u8) -> Option<&XraySlot> {
    self
      .slots
      .iter()
      .map(|imported| &imported.slot)
      .find(|slot| slot.number == Some(number))
  }

  /// Returns whether an outfit gives the belt its places, as in every game but Shadow of Chernobyl.
  pub(crate) fn is_belt_granted(&self) -> bool {
    self.game != Some(GameMtlVersion::ShadowOfChernobyl) && self.slots.iter().any(|it| it.slot.number.is_none())
  }

  /// Returns the equip types of an item of `type` that names the slot `number` and may hang on the belt or not.
  pub(crate) fn list_equip_types(&self, number: Option<u8>, is_on_belt: bool, r#type: ItemType) -> Vec<&'static str> {
    self
      .slots
      .iter()
      .filter(|imported| Self::is_fitting(imported.slot, number, is_on_belt, r#type))
      .map(|imported| imported.slot.equip_type)
      .collect()
  }

  /// Writes every equip type and slot, and the actions that draw the slots.
  pub(crate) fn write(&self) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for imported in &self.slots {
      text.push(
        imported.slot.equip_type,
        &DefinitionWriter::new::<EquipTypeDefinition>().finish(),
      );
    }

    for ImportedSlot {
      slot,
      is_drawn,
      is_kept_on_drop,
      is_filled,
    } in &self.slots
    {
      let mut writer: DefinitionWriter = DefinitionWriter::new::<SlotDefinition>();

      writer.write("order", slot.order);
      writer.write("takes", self.list_taken(*slot).join(", "));

      if *is_filled {
        writer.write("fills_from", slot.equip_type);
      }

      writer.write("is_drawn", is_drawn);

      writer.write("is_kept_on_drop", is_kept_on_drop);
      writer.write("is_refilled", *is_filled && slot.is_refilled());

      if let Some(share) = slot.worn_share {
        writer.write("worn_share", share);
      }

      text.push(slot.name, &writer.finish());
    }

    for ImportedSlot { slot, .. } in self.slots.iter().filter(|imported| imported.is_drawn) {
      let Some(action) = slot.get_input_action() else {
        continue;
      };
      let mut writer: DefinitionWriter = DefinitionWriter::new::<InputActionDefinition>();

      writer.write("slots", slot.name);
      text.push(&action, &writer.finish());
    }

    text
  }

  /// Writes the slots of the actor, or those of a stalker, which puts on no outfit and hangs nothing on a belt.
  pub(crate) fn write_creature(&self, inventory: &mut DefinitionWriter, is_actor: bool) {
    for ImportedSlot { slot, .. } in &self.slots {
      if !is_actor && matches!(slot.number, None | Some(XraySlot::OUTFIT)) {
        continue;
      }

      let places: u32 = if slot.number.is_some() { 1 } else { self.fixed_belt };

      inventory.write(&format!("slots.{}", slot.name), places);
    }
  }

  /// Returns the equip types that `slot` takes. In Call of Pripyat pistols and rifles go into each other's slots
  /// (`CUIActorMenu::CanSetItemToList`).
  fn list_taken(&self, slot: XraySlot) -> Vec<&'static str> {
    const ARMS: [u8; 2] = [XraySlot::PISTOL, XraySlot::RIFLE];

    let is_shared: bool = matches!(self.game, None | Some(GameMtlVersion::CallOfPripyat))
      && slot.number.is_some_and(|number| ARMS.contains(&number));

    if !is_shared {
      return vec![slot.equip_type];
    }

    ARMS
      .into_iter()
      .filter_map(|number| Some(self.find(number)?.equip_type))
      .collect()
  }

  /// Returns whether an item of `type`, which names the slot `number` and may hang on the belt or not, is written as
  /// one for `slot`. Other items than helmets name the helmet's slot, such as flares, and are never worn.
  fn is_fitting(slot: XraySlot, number: Option<u8>, is_on_belt: bool, r#type: ItemType) -> bool {
    match slot.number {
      None => is_on_belt,
      Some(XraySlot::HELMET) => number == slot.number && r#type == ItemType::Helmet,
      Some(_) => number == slot.number,
    }
  }

  /// Counts the slots that `inventory` declares, each by its `slot_persistent_N`, up to the first missing one
  /// (`CInventory::CInventory`).
  fn count_declared(inventory: ConfigSection<'_>) -> u8 {
    (1..=u8::MAX)
      .take_while(|number| inventory.contains_key(&format!("slot_persistent_{number}")))
      .last()
      .unwrap_or(0)
  }

  /// Reads `slot` as `inventory` declares it, filled by nothing yet; `None` for a slot that the tree does not have. A
  /// tree that declares none, which X-Ray would give no slot, gets every one, and the bolt alone stays in hand on a
  /// drop.
  ///
  /// Shadow of Chernobyl's configs do not say what can be taken in hand, which its code does.
  fn read_slot(slot: XraySlot, inventory: Option<ConfigSection<'_>>, is_first: bool) -> Option<ImportedSlot> {
    let imported: ImportedSlot = ImportedSlot {
      slot,
      is_drawn: false,
      is_kept_on_drop: false,
      is_filled: false,
    };
    // The belt is no slot of X-Ray's.
    let Some(number) = slot.number else {
      return Some(imported);
    };
    let Some((inventory, count)) = inventory
      .map(|inventory| (inventory, Self::count_declared(inventory)))
      .filter(|(_, count)| *count > 0)
    else {
      return Some(ImportedSlot {
        is_drawn: slot.is_drawn,
        is_kept_on_drop: number == XraySlot::BOLT,
        ..imported
      });
    };

    (number <= count).then(|| ImportedSlot {
      is_drawn: inventory
        .get_bool(&format!("slot_active_{number}"))
        .unwrap_or(is_first && slot.is_drawn),
      is_kept_on_drop: inventory
        .get_bool(&format!("slot_persistent_{number}"))
        .unwrap_or(false),
      ..imported
    })
  }
}
