use std::sync::Arc;

use xrf_game_inventory::{AttachedModel, ItemAppearance};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderSpawnGroup;
use xrf_visual::BoneVisibility;
use xrf_world::{WorldHostAttachment, WorldHostObject, WorldObjectKey, WorldObjectMobility, WorldObjectModel};

/// World objects that show what is fitted to a drawn item, standing free or in the hands.
pub(crate) struct GameItemLook<'a> {
  /// Look of the item; `None` for one whose model always looks the same.
  pub(crate) appearance: Option<&'a ItemAppearance>,
  pub(crate) item: ObjectId,
  /// Key that the item's own model is drawn by.
  pub(crate) key: WorldObjectKey,
  pub(crate) group: Option<RenderSpawnGroup>,
  pub(crate) mobility: WorldObjectMobility,
}

impl GameItemLook<'_> {
  /// Returns the nodes that the item's own model hides.
  pub(crate) fn list_bone_visibility(&self) -> Vec<BoneVisibility> {
    self
      .appearance
      .map(|appearance| Self::hide(&appearance.hidden_nodes))
      .unwrap_or_default()
  }

  /// Returns the model drawn for `attached`, which hangs at a socket.
  pub(crate) fn get_attached_model(attached: &AttachedModel) -> WorldObjectModel {
    WorldObjectModel {
      visual: Arc::clone(&attached.visual),
      pose: None,
      // It may hide nodes, and carry models at its own sockets.
      is_animated: true,
    }
  }

  /// Appends the models that hang at the sockets of the item's own, each by the id of its object.
  pub(crate) fn append_attachments(&self, objects: &mut Vec<WorldHostObject>) {
    let attachments: &[AttachedModel] = self.appearance.map_or(&[], |appearance| &appearance.attachments);

    objects.extend(attachments.iter().map(|attached| WorldHostObject {
      key: WorldObjectKey::new(attached.item.get_raw()),
      pick: attached.item.get_index(),
      model: Self::get_attached_model(attached),
      transform: Mat4::IDENTITY,
      attachment: Some(WorldHostAttachment {
        parent: if attached.parent == self.item {
          self.key
        } else {
          WorldObjectKey::new(attached.parent.get_raw())
        },
        bone: Arc::clone(&attached.socket),
        is_root_locked: false,
      }),
      bone_visibility: Self::hide(&attached.hidden_nodes),
      group: self.group,
      mobility: self.mobility,
    }));
  }

  fn hide(nodes: &[Arc<str>]) -> Vec<BoneVisibility> {
    nodes
      .iter()
      .map(|node| BoneVisibility {
        bone: Arc::clone(node),
        is_visible: false,
      })
      .collect()
  }
}
