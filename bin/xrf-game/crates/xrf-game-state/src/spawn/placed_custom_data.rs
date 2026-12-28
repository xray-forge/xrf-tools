use xrf_game_objects::Placement;

/// Custom data text of a placed object, with the object's name, which the parser reports as the origin.
#[derive(Debug)]
pub(crate) struct PlacedCustomData {
  pub(crate) name: String,
  pub(crate) text: String,
}

impl PlacedCustomData {
  /// Returns the custom data text of the object of `placement`; `None` for a class without any.
  pub(crate) fn of_placement(placement: &Placement) -> Option<Self> {
    Some(Self {
      name: placement.object.header.name.clone(),
      text: placement.object.inherited.get_custom_data()?.clone(),
    })
  }
}
