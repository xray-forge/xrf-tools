use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::inventory::inventory::Inventory;
use crate::item::attached_model::AttachedModel;
use crate::item::item_appearance::ItemAppearance;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_mount::ItemMount;

impl Inventory<'_> {
  /// Returns what the model of `item` shows by what is in the item's own slots, or `None` for anything whose model
  /// always looks the same.
  pub fn find_appearance(self, registry: &ObjectRegistry, item: ObjectId) -> Option<Arc<ItemAppearance>> {
    let bare: &Arc<ItemAppearance> = self
      .items
      .get_bare_appearance(&registry.get_records().get(item)?.entity)?;

    if registry.get_children(item).is_empty() {
      return Some(Arc::clone(bare));
    }

    let mut attachments: Vec<AttachedModel> = Vec::new();
    let hidden_nodes: Vec<Arc<str>> = self.fit_mounts(registry, item, &mut attachments);

    Some(Arc::new(ItemAppearance {
      hidden_nodes,
      attachments,
    }))
  }

  /// Returns the nodes that the model of `item` hides, and adds the models that hang on it to `attachments`, each
  /// before those that hang on that one.
  fn fit_mounts(
    self,
    registry: &ObjectRegistry,
    item: ObjectId,
    attachments: &mut Vec<AttachedModel>,
  ) -> Vec<Arc<str>> {
    let Some(definition): Option<&ItemDefinition> = self.find_definition(registry, item) else {
      return Vec::new();
    };

    for mount in &definition.mounts {
      let Some(socket) = &mount.socket else {
        continue;
      };
      let Some((fitted, visual)) = self
        .find_mounted(registry, item, mount)
        .and_then(|fitted| Some((fitted, registry.get_visuals().get(fitted)?)))
      else {
        continue;
      };
      let index: usize = attachments.len();

      attachments.push(AttachedModel {
        item: fitted,
        parent: item,
        socket: Arc::from(socket.as_str()),
        visual: Arc::clone(&visual.name),
        hidden_nodes: Vec::new(),
      });
      attachments[index].hidden_nodes = self.fit_mounts(registry, fitted, attachments);
    }

    definition.list_hidden_nodes(|mount| self.find_mounted(registry, item, mount).is_some())
  }

  /// Returns the item that `mount` of `item` shows, or `None` for an empty slot.
  fn find_mounted(self, registry: &ObjectRegistry, item: ObjectId, mount: &ItemMount) -> Option<ObjectId> {
    self.get_slot_item(registry, item, self.config.slots.find(mount.slot.get_name())?)
  }
}
