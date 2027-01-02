use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{
  RenderObject, StaticModelMobility, StaticModelPlace, StaticObjectSkyVisibility, StaticObjectTransform,
};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::BoneVisibility;

use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_mobility::WorldObjectMobility;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::spawn::world_spawn_object::WorldSpawnObject;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;

/// Object its origin wants in the scene: key, model, placement, lighting progress, and handle while placed.
#[derive(Debug)]
pub(crate) struct WantedObject {
  pub key: WorldObjectKey,
  pub model: WorldObjectModel,
  /// Transform, drawn lighting and group; `object` is the pick and hiding name.
  pub place: StaticModelPlace,
  pub lighting: ObjectLighting,
  /// Latest settled lighting, which the drawn one blends toward.
  pub estimate: Option<StaticObjectSkyVisibility>,
  /// Place of the latest lighting request, in renderer space.
  pub estimated_at: Vec3,
  /// Scene handle while placed.
  pub standing: Option<ProxyHandle<RenderObject>>,
  /// Parent bone the object is attached to, which its transform is relative to; the object is placed only after its
  /// parent.
  pub attachment: Option<WorldHostAttachment>,
  /// Whether the parent was found to lack the bone, which is logged once.
  pub is_bone_missing: bool,
  /// Changes of bone visibility over the skinned visual's own, in order; empty shows every bone.
  pub bone_visibility: Vec<BoneVisibility>,
}

impl WantedObject {
  /// Creates the wanted object of a spawned object, keyed by its index.
  pub(crate) fn from_spawn(object: &WorldSpawnObject, model: WorldObjectModel) -> Self {
    Self::new(
      WorldObjectKey::new(u64::from(object.index)),
      model,
      StaticModelPlace {
        object: object.index,
        transform: Mat4::from_cols_array(&object.transform),
        lighting: None,
        group: object.group.get_index(),
        mobility: StaticModelMobility::Static,
      },
    )
  }

  /// Creates the wanted object of a provider's object.
  pub(crate) fn from_host(hosted: WorldHostObject) -> Self {
    let place: StaticModelPlace = StaticModelPlace {
      object: hosted.pick,
      transform: hosted.transform,
      lighting: None,
      group: Self::get_group_index(&hosted),
      mobility: Self::get_mobility(&hosted),
    };

    Self {
      attachment: hosted.attachment,
      bone_visibility: hosted.bone_visibility,
      ..Self::new(hosted.key, hosted.model, place)
    }
  }

  fn new(key: WorldObjectKey, model: WorldObjectModel, place: StaticModelPlace) -> Self {
    Self {
      key,
      model,
      place,
      lighting: ObjectLighting::Unsettled,
      estimate: None,
      estimated_at: place.transform.w_axis.truncate(),
      standing: None,
      attachment: None,
      is_bone_missing: false,
      bone_visibility: Vec::new(),
    }
  }

  /// Returns whether the object is first-person, which takes no lighting estimate.
  pub(crate) fn is_first_person(&self) -> bool {
    self.place.mobility == StaticModelMobility::FirstPerson
  }

  /// Returns whether posing the object needs its visual's skeleton: to play the host's motions or find hidden bones.
  pub(crate) fn needs_skeleton(&self) -> bool {
    self.model.is_animated || !self.bone_visibility.is_empty()
  }

  /// Returns whether the provider's object equals this one in visual, pose, pick, group, mobility, attachment, bone
  /// visibility and transform.
  pub(crate) fn is_unchanged(&self, hosted: &WorldHostObject) -> bool {
    self.is_same_but_place(hosted) && self.place.transform == hosted.transform
  }

  /// Returns whether the object is movable and only its transform changed, so a transform update is enough.
  pub(crate) fn is_only_moved(&self, hosted: &WorldHostObject) -> bool {
    self.place.mobility.is_moving() && self.is_same_but_place(hosted)
  }

  /// Applies a movable object's next transform, adding it to `updated` while placed, and returns whether the object
  /// moved in the world, so its lighting may change.
  ///
  /// A static object stays. An attached one's transform is relative to its parent's bone, so the animation places it
  /// instead, and it takes its parent's lighting.
  pub(crate) fn follow(&mut self, moved: WorldHostTransform, updated: &mut Vec<StaticObjectTransform>) -> bool {
    if !self.place.mobility.is_moving() || self.place.transform == moved.transform {
      return false;
    }

    self.place.transform = moved.transform;

    if self.attachment.is_some() {
      return false;
    }

    if let Some(handle) = self.standing {
      updated.push(StaticObjectTransform {
        handle,
        transform: moved.transform,
        is_teleport: moved.is_teleport,
      });
    }

    true
  }

  fn is_same_but_place(&self, hosted: &WorldHostObject) -> bool {
    self.model == hosted.model
      && self.place.object == hosted.pick
      && self.place.group == Self::get_group_index(hosted)
      && self.place.mobility == Self::get_mobility(hosted)
      && self.attachment == hosted.attachment
      && self.bone_visibility == hosted.bone_visibility
  }

  /// Returns the mobility a hosted object is drawn with: a static attached object is movable, since the animation moves
  /// it to its bone.
  fn get_mobility(hosted: &WorldHostObject) -> StaticModelMobility {
    match hosted.mobility {
      WorldObjectMobility::Static if hosted.attachment.is_some() => StaticModelMobility::Movable,
      mobility => mobility.into(),
    }
  }

  /// Returns the index of a hosted object's visibility group, counted from one; zero, always shown, without a spawn
  /// group.
  fn get_group_index(hosted: &WorldHostObject) -> u32 {
    hosted.group.map_or(0, |group| group.get_index())
  }
}
