use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectMagazine, ObjectRegistry};

use crate::appearance::attached_model::AttachedModel;
use crate::appearance::item_appearance::ItemAppearance;
use crate::appearance::item_mount::ItemMount;
use crate::inventory::inventory::Inventory;
use crate::item::item_definition::ItemDefinition;

impl Inventory<'_> {
  /// Returns what the model of `item` shows by what is in the item's own slots and which rounds are loaded, or `None`
  /// for anything whose model always looks the same.
  pub fn find_appearance(self, registry: &ObjectRegistry, item: ObjectId) -> Option<Arc<ItemAppearance>> {
    self.find_appearance_loading(registry, item, None)
  }

  /// Returns what the model of `item` shows as [`Self::find_appearance`] does, with a round in the magazine `loading`
  /// too, as in the hands of who is loading it.
  pub fn find_appearance_loading(
    self,
    registry: &ObjectRegistry,
    item: ObjectId,
    loading: Option<ObjectMagazine>,
  ) -> Option<Arc<ItemAppearance>> {
    let definition: &ItemDefinition = self.find_definition(registry, item)?;
    let bare: &Arc<ItemAppearance> = self
      .items
      .get_bare_appearance(&registry.get_records().get(item)?.entity)?;

    let is_bare: bool = [
      (&definition.loaded_nodes, false),
      (&definition.secondary_loaded_nodes, true),
    ]
    .iter()
    .all(|(nodes, is_secondary)| {
      nodes.is_empty()
        || !Self::is_loaded(
          registry,
          ObjectMagazine {
            item,
            is_secondary: *is_secondary,
          },
          loading,
        )
    });

    if is_bare && registry.get_children(item).is_empty() {
      return Some(Arc::clone(bare));
    }

    let mut attachments: Vec<AttachedModel> = Vec::new();
    let hidden_nodes: Vec<Arc<str>> = self.fit_mounts(registry, item, loading, &mut attachments);

    Some(Arc::new(ItemAppearance {
      hidden_nodes,
      attachments,
    }))
  }

  /// Returns whether a round is in `magazine`, or on its way there as the one `loading`.
  fn is_loaded(registry: &ObjectRegistry, magazine: ObjectMagazine, loading: Option<ObjectMagazine>) -> bool {
    loading == Some(magazine) || registry.get_magazine(magazine).is_some_and(|row| row.rounds > 0)
  }

  /// Returns the nodes that the model of `item` hides, with a round in the magazine `loading`, and adds the models that
  /// hang on it to `attachments`, each before those that hang on that one.
  fn fit_mounts(
    self,
    registry: &ObjectRegistry,
    item: ObjectId,
    loading: Option<ObjectMagazine>,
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
      attachments[index].hidden_nodes = self.fit_mounts(registry, fitted, loading, attachments);
    }

    definition.list_hidden_nodes(
      |mount| self.find_mounted(registry, item, mount),
      |fitted, is_secondary| {
        let magazine: ObjectMagazine = ObjectMagazine {
          item: fitted.unwrap_or(item),
          is_secondary,
        };

        Self::is_loaded(registry, magazine, loading)
      },
    )
  }

  /// Returns the item that `mount` of `item` shows, or `None` for an empty slot.
  fn find_mounted(self, registry: &ObjectRegistry, item: ObjectId, mount: &ItemMount) -> Option<ObjectId> {
    self.get_slot_item(registry, item, self.config.slots.find(mount.slot.get_name())?)
  }
}
