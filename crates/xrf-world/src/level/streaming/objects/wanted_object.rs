use std::sync::Arc;

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{
  RenderObject, RenderSpawnObject, StaticModelMobility, StaticModelPlace, StaticObjectHemisphere, StaticObjectTransform,
};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::BoneVisibility;

use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_host_object::WorldHostObject;
use crate::host::object::world_host_transform::WorldHostTransform;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::models::model_name::ModelName;

/// Object its origin wants in the scene: key, model, placement, lighting progress, and handle while placed.
#[derive(Debug)]
pub(crate) struct WantedObject {
  pub key: WorldObjectKey,
  pub model: ModelName,
  /// Transform, drawn lighting and group; `object` is the pick and hiding name.
  pub place: StaticModelPlace,
  pub lighting: ObjectLighting,
  /// Latest settled lighting, which the drawn one blends toward.
  pub estimate: Option<StaticObjectHemisphere>,
  /// Where its latest lighting estimate was requested, in renderer space.
  pub estimated_at: Vec3,
  /// Scene handle while placed.
  pub standing: Option<ProxyHandle<RenderObject>>,
  /// The parent bone it hangs from, its transform then from that bone; it stands only once its parent does.
  pub attachment: Option<WorldHostAttachment>,
  /// The bones shown or hidden over its skinned visual's, in order; empty for every bone shown.
  pub bone_visibility: Vec<BoneVisibility>,
}

impl WantedObject {
  /// A level's spawned object as `model`, keyed by its index.
  pub(crate) fn from_spawn(object: &RenderSpawnObject, model: ModelName) -> Self {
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

  /// A provider's object.
  pub(crate) fn from_host(hosted: WorldHostObject) -> Self {
    let place: StaticModelPlace = StaticModelPlace {
      object: hosted.pick,
      transform: hosted.transform,
      lighting: None,
      group: Self::get_group_index(&hosted),
      mobility: hosted.mobility.into(),
    };
    let model: ModelName = ModelName {
      visual: hosted.visual,
      pose: hosted.pose,
      is_animated: hosted.is_animated,
    };

    Self {
      attachment: hosted.attachment,
      bone_visibility: hosted.bone_visibility,
      ..Self::new(hosted.key, model, place)
    }
  }

  fn new(key: WorldObjectKey, model: ModelName, place: StaticModelPlace) -> Self {
    Self {
      key,
      model,
      place,
      lighting: ObjectLighting::Unsettled,
      estimate: None,
      estimated_at: place.transform.w_axis.truncate(),
      standing: None,
      attachment: None,
      bone_visibility: Vec::new(),
    }
  }

  /// Whether it stands from the eye, which no lighting estimate lights.
  pub(crate) fn is_first_person(&self) -> bool {
    self.place.mobility == StaticModelMobility::FirstPerson
  }

  /// Whether the provider still names it as it is: same visual, pose, pick, group, mobility, attachment, bones shown
  /// and transform.
  pub(crate) fn is_unchanged(&self, hosted: &WorldHostObject) -> bool {
    self.is_same_but_place(hosted) && self.place.transform == hosted.transform
  }

  /// Whether it moves and the provider names it changed in nothing but its transform, which takes a transform update.
  pub(crate) fn is_only_moved(&self, hosted: &WorldHostObject) -> bool {
    self.place.mobility.is_moving() && self.is_same_but_place(hosted)
  }

  /// Takes a moving object's next transform, adding the update to `updated` while it stands, and returns whether it
  /// moved; a static one stays. An attached object's transform is from its parent's bone, which the animation places it
  /// by.
  pub(crate) fn follow(&mut self, moved: WorldHostTransform, updated: &mut Vec<StaticObjectTransform>) -> bool {
    if !self.place.mobility.is_moving() || self.place.transform == moved.transform {
      return false;
    }

    self.place.transform = moved.transform;

    if let Some(handle) = self.standing.filter(|_| self.attachment.is_none()) {
      updated.push(StaticObjectTransform {
        handle,
        transform: moved.transform,
        is_teleport: moved.is_teleport,
      });
    }

    true
  }

  fn is_same_but_place(&self, hosted: &WorldHostObject) -> bool {
    (Arc::ptr_eq(&self.model.visual, &hosted.visual) || self.model.visual == hosted.visual)
      && self.model.pose == hosted.pose
      && self.model.is_animated == hosted.is_animated
      && self.place.object == hosted.pick
      && self.place.group == Self::get_group_index(hosted)
      && self.place.mobility == StaticModelMobility::from(hosted.mobility)
      && self.attachment == hosted.attachment
      && self.bone_visibility == hosted.bone_visibility
  }

  /// A hosted object's visibility group index, from one; zero, always shown, without a spawn group.
  fn get_group_index(hosted: &WorldHostObject) -> u32 {
    hosted.group.map_or(0, |group| group.get_index())
  }
}
