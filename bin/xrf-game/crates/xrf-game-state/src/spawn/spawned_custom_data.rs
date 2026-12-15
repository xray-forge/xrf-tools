use xrf_spawn::AlifeObject;

/// The custom data text a spawn object's packet holds, with the spawn id it is kept by and the object's name, which its
/// parse names as the text's origin.
#[derive(Debug)]
pub(crate) struct SpawnedCustomData {
  pub(crate) spawn_id: u16,
  pub(crate) name: String,
  pub(crate) text: String,
}

impl SpawnedCustomData {
  /// Takes `object`'s custom data text; `None` for a class carrying none.
  pub(crate) fn of_object(object: &AlifeObject) -> Option<Self> {
    Some(Self {
      spawn_id: object.header.spawn_id,
      name: object.header.name.clone(),
      text: object.inherited.get_custom_data()?.clone(),
    })
  }
}
