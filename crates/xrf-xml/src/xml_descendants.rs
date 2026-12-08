/// An element of either tree as their walks see it: its child elements, in document order.
pub(crate) trait XmlBranch: Sized {
  fn get_child_elements(&self) -> &[Self];
}

/// A walk over elements in document order, depth first: an element, then its children's subtrees, then its siblings.
///
/// One walk serves both trees, so [`crate::XmlDocument`] and [`crate::XmlSourceDocument`] visit elements in the same
/// order. It keeps its own stack rather than recursing, so a walk's depth costs heap, not call frames.
pub(crate) struct XmlDescendants<'a, T> {
  stack: Vec<&'a T>,
}

impl<'a, T: XmlBranch> XmlDescendants<'a, T> {
  /// The descendants of `element`, without `element` itself.
  pub(crate) fn excluding(element: &'a T) -> Self {
    Self {
      stack: element.get_child_elements().iter().rev().collect(),
    }
  }

  /// `element` and then its descendants, as a document's walk from its root.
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
