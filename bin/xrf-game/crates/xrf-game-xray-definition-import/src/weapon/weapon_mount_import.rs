use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::SectionNames;
use xrf_game_contract::ItemType;
use xrf_game_definition::{DefinitionChoice, DefinitionWriter};
use xrf_game_inventory::{EquipTypeDefinition, SlotDefinition, WornShare};
use xrf_weapon::{WEAPON_ADDON_KINDS, WeaponAddon, WeaponAddonKind, WeaponAddonSlot, WeaponAddonStatus, WeaponAddons};

use crate::import::config_reader::ConfigReader;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_sections::ObjectSections;
use crate::item::item_type_import::ItemTypeImport;
use crate::slot::xray_slot::XraySlot;
use crate::weapon::weapon_mount::WeaponMount;

/// Import of the scopes, silencers and launchers that guns take, as attachments that fit slots of the guns.
///
/// In X-Ray each gun lists the items it takes. Here an attachment tells what it is and a gun what it has a place for,
/// so guns that take the same items share a slot, and a new item of that equip type fits them all.
pub(crate) struct WeaponMountImport {
  mounts: Vec<WeaponMount>,
  /// Addons of each gun by its definition name, with the items of the tree alone.
  guns: BTreeMap<String, WeaponAddons>,
}

impl WeaponMountImport {
  /// File for the slots of guns and the equip types of attachments, under a tree's `definitions`.
  const PATH: &'static str = "equipment/mounts.ltx";

  /// Start of the names of X-Ray's attachments, which an equip type goes without.
  const PREFIX: &'static str = "wpn_addon_";

  /// Node of the grenade in a launcher under the barrel (`CWeaponMagazinedWGrenade::UpdateGrenadeVisibility`).
  const GRENADE_NODE: &'static str = "grenade";

  /// Order of the first slot, past those of creatures, and the step to the next.
  const FIRST_ORDER: usize = 200;
  const ORDER_STEP: usize = 10;

  /// Reads what each gun of `items` takes, with a note for a key that does not read and for each addon that is no item.
  pub(crate) fn read<'a>(
    config: &'a ConfigReader<'a>,
    items: &ObjectSections<'a>,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Self {
    let guns: BTreeMap<String, WeaponAddons> = items
      .iter()
      .filter(|item| {
        matches!(
          ItemTypeImport::read(&item.class),
          ItemType::Firearm | ItemType::Launcher
        )
      })
      .map(|item| {
        let mut addons: WeaponAddons =
          WeaponAddons::read_with(&|name| config.find(name), item.name, &mut |key, problem| {
            notes.push(DefinitionImportNote::of_key(
              item.name,
              key,
              format!("{problem}, so no attachment is written of it"),
            ));
          });

        for slot in &mut addons.slots {
          slot.addons.retain(|addon| {
            let is_item: bool = items.find(&addon.section).is_some();

            if !is_item {
              notes.push(DefinitionImportNote::of_section(
                item.name,
                &format!(
                  "takes the addon '{}', which is no item, so it is left out",
                  addon.section
                ),
              ));
            }

            is_item
          });

          if slot.addons.iter().any(|addon| addon.offset != slot.addons[0].offset) {
            notes.push(DefinitionImportNote::of_section(
              item.name,
              &format!(
                "draws {} at different places of its picture, so all are written at that of the first",
                Self::list_items(slot).join(", ")
              ),
            ));
          }
        }

        (item.definition_name.clone(), addons)
      })
      .collect();
    let mut import: Self = Self {
      mounts: Vec::new(),
      guns: BTreeMap::new(),
    };

    // By kind first, so that scopes come before silencers, and launchers last.
    for entry in WEAPON_ADDON_KINDS {
      for slot in guns
        .values()
        .flat_map(|addons| &addons.slots)
        .filter(|slot| slot.kind == entry.kind)
      {
        import.add(slot);
      }
    }

    Self { guns, ..import }
  }

  /// Adds the mount of `slot`, unless no item fits it or a mount for the same items is there.
  fn add(&mut self, slot: &WeaponAddonSlot) {
    let items: Vec<String> = Self::list_items(slot);

    if items.is_empty() || self.find(slot).is_some() {
      return;
    }

    let name: &str = items[0].strip_prefix(Self::PREFIX).unwrap_or(&items[0]);
    let equip_type: String = (1..)
      .map(|number| match number {
        1 => name.to_owned(),
        number => format!("{name}_{number}"),
      })
      .find(|name| {
        self.mounts.iter().all(|mount| mount.equip_type != *name)
          && XraySlot::ALL.iter().all(|slot| slot.equip_type != *name)
      })
      .expect("the names go on without end");

    self.mounts.push(WeaponMount {
      equip_type,
      kind: slot.kind,
      items,
    });
  }

  /// Returns the mount for the items that fit `slot`, in whatever order it lists them.
  fn find(&self, slot: &WeaponAddonSlot) -> Option<&WeaponMount> {
    let items: Vec<String> = Self::list_items(slot);

    self.mounts.iter().find(|mount| {
      mount.kind == slot.kind && mount.items.len() == items.len() && items.iter().all(|item| mount.items.contains(item))
    })
  }

  /// Returns the definition names of the items that fit `slot`, each once.
  fn list_items(slot: &WeaponAddonSlot) -> Vec<String> {
    let mut items: Vec<String> = Vec::new();

    for WeaponAddon { section, .. } in &slot.addons {
      let name: String = SectionNames::get_name(section).into_owned();

      if !items.contains(&name) {
        items.push(name);
      }
    }

    items
  }

  /// Returns the equip types of the item `name` as an attachment, none for any other.
  pub(crate) fn list_equip_types(&self, name: &str) -> impl Iterator<Item = &str> {
    self
      .mounts
      .iter()
      .filter(move |mount| mount.items.iter().any(|item| item == name))
      .map(|mount| mount.equip_type.as_str())
  }

  /// Returns whether the gun `name` has an attachment of `kind` built in, takes one or neither; `None` for no gun.
  pub(crate) fn find_status(&self, name: &str, kind: WeaponAddonKind) -> Option<WeaponAddonStatus> {
    self
      .guns
      .get(name)?
      .slots
      .iter()
      .find(|slot| slot.kind == kind)
      .map(|slot| slot.status)
  }

  /// Returns the definition names of the attachments of `kind`, each once, by name.
  pub(crate) fn list_items_of(&self, kind: WeaponAddonKind) -> BTreeSet<&str> {
    self
      .mounts
      .iter()
      .filter(|mount| mount.kind == kind)
      .flat_map(|mount| mount.items.iter().map(String::as_str))
      .collect()
  }

  /// Returns the definition names of the attachments of `kind` that the gun `name` takes, each once.
  pub(crate) fn list_items_on(&self, name: &str, kind: WeaponAddonKind) -> Vec<String> {
    self
      .guns
      .get(name)
      .into_iter()
      .flat_map(|addons| &addons.slots)
      .filter(|slot| slot.kind == kind)
      .flat_map(Self::list_items)
      .collect()
  }

  /// Returns whether the item `name` is an attachment of `kind`.
  pub(crate) fn is_attachment(&self, name: &str, kind: WeaponAddonKind) -> bool {
    self
      .mounts
      .iter()
      .any(|mount| mount.kind == kind && mount.items.iter().any(|item| item == name))
  }

  /// Returns the attachments on a gun `name` whose spawn has `flags`, by its first fitting item of each kind. X-Ray
  /// keeps which one for scopes alone, in a number that a spawn lacks.
  pub(crate) fn list_fitted(&self, name: &str, flags: u8) -> Vec<String> {
    self
      .guns
      .get(name)
      .into_iter()
      .flat_map(|addons| &addons.slots)
      .filter(|slot| flags & slot.kind.get_flag() != 0)
      .filter_map(|slot| Self::list_items(slot).into_iter().next())
      .collect()
  }

  /// Writes to `item` the slots of the gun `name`, and the parts of its model that show what is in them. Any other item
  /// writes nothing.
  ///
  /// The models of X-Ray's guns have a part for each kind of attachment, whether the gun takes one or not. A part that
  /// is built in is shown as the rest of the gun.
  pub(crate) fn write_gun(&self, item: &mut DefinitionWriter, name: &str) {
    let Some(addons) = self.guns.get(name) else {
      return;
    };
    let mut hidden: Vec<&str> = Vec::new();
    let mut written: usize = 0;

    for slot in &addons.slots {
      let mount: Option<&WeaponMount> = self.find(slot);
      let list = |is_shown_fitted: bool, is_shown_bare: bool| -> Vec<&str> {
        slot
          .bones
          .iter()
          .filter(|bone| bone.is_shown_fitted == is_shown_fitted && bone.is_shown_bare == is_shown_bare)
          .map(|bone| bone.name)
          .collect()
      };

      hidden.extend(list(false, false));

      if slot.status == WeaponAddonStatus::Permanent {
        if slot.kind == WeaponAddonKind::GrenadeLauncher {
          item.write("secondary_loaded_nodes", Self::GRENADE_NODE);
        }

        continue;
      }

      let Some(mount) = mount else {
        hidden.extend(list(true, false));

        continue;
      };

      written += 1;

      let part: String = format!("mounts.{written}");

      item.write(&format!("slots.{}", mount.get_slot()), 1);
      item.write(&format!("{part}.slot"), mount.get_slot());

      for (field, nodes) in [("shown_nodes", list(true, false)), ("hidden_nodes", list(false, true))] {
        if !nodes.is_empty() {
          item.write(&format!("{part}.{field}"), nodes.join(", "));
        }
      }

      if slot.kind == WeaponAddonKind::GrenadeLauncher {
        item.write(&format!("{part}.loaded_nodes"), Self::GRENADE_NODE);
      }

      if let Some(addon) = slot.addons.first() {
        item.write(&format!("{part}.picture_x"), addon.offset.x);
        item.write(&format!("{part}.picture_y"), addon.offset.y);
      }
    }

    if !hidden.is_empty() {
      item.write("hidden_nodes", hidden.join(", "));
    }
  }

  /// Writes the equip type and the slot of each mount.
  pub(crate) fn write(&self) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for mount in &self.mounts {
      text.push(
        &mount.equip_type,
        &DefinitionWriter::new::<EquipTypeDefinition>().finish(),
      );
    }

    for (index, mount) in self.mounts.iter().enumerate() {
      let mut slot: DefinitionWriter = DefinitionWriter::new::<SlotDefinition>();

      slot.write("order", Self::FIRST_ORDER + index * Self::ORDER_STEP);
      slot.write("takes", &mount.equip_type);
      slot.write("worn_share", WornShare::Full.get_name());
      text.push(&mount.get_slot(), &slot.finish());
    }

    text
  }
}
