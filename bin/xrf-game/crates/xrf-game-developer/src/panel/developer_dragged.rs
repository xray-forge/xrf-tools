/// Value a panel drag value holds while dragged or typed, keyed by it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DeveloperDragged {
  pub key: String,
  pub value: f32,
}
