/// The value one of a panel's drag values holds while it is dragged or typed into, by the key naming it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DeveloperDragged {
  pub key: String,
  pub value: f32,
}
