/// Element whose child elements a walk visits, in document order.
pub(crate) trait XmlBranch: Sized {
  fn get_child_elements(&self) -> &[Self];
}
