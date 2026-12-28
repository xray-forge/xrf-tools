use xray_spawn::{AlifeObject, SpawnId};

/// Custom data text of a spawn object's packet, with the object's spawn id and its name, which the parser reports as
/// the origin.
#[derive(Debug)]
pub(crate) struct SpawnedCustomData {
  pub(crate) spawn_id: SpawnId,
  pub(crate) name: String,
  pub(crate) text: String,
}

impl SpawnedCustomData {
  /// Returns the custom data text of `object`; `None` for a class without any.
  pub(crate) fn of_object(object: &AlifeObject) -> Option<Self> {
    Some(Self {
      spawn_id: object.header.spawn_id,
      name: object.header.name.clone(),
      text: object.inherited.get_custom_data()?.clone(),
    })
  }
}
