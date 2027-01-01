/// Link of a patrol path between two of its points, by their indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AnnotationLink {
  pub from: usize,
  pub to: usize,
}
