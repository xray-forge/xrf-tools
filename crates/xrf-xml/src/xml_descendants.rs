/// Element whose child elements a walk visits, in document order.
pub(crate) trait XmlBranch: Sized {
  fn get_child_elements(&self) -> &[Self];
}

/// Walk over elements in document order, depth first, shared by [`crate::XmlDocument`] and
/// [`crate::XmlSourceDocument`].
///
/// It keeps its own stack rather than recursing, so depth costs heap, not call frames.
pub(crate) struct XmlDescendants<'a, T> {
  stack: Vec<&'a T>,
}

impl<'a, T: XmlBranch> XmlDescendants<'a, T> {
  /// Walks the descendants of `element`, without `element` itself.
  pub(crate) fn excluding(element: &'a T) -> Self {
    Self {
      stack: element.get_child_elements().iter().rev().collect(),
    }
  }

  /// Walks `element` and then its descendants.
  pub(crate) fn including(element: &'a T) -> Self {
    Self { stack: vec![element] }
  }
}

impl<'a, T: XmlBranch> Iterator for XmlDescendants<'a, T> {
  type Item = &'a T;

  fn next(&mut self) -> Option<Self::Item> {
    let element: &'a T = self.stack.pop()?;

    self.stack.extend(element.get_child_elements().iter().rev());

    Some(element)
  }
}
