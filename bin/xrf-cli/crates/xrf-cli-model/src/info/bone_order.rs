/// Place of a bone among those under the same one: by name, then by its line and last by its place in the file.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct BoneOrder {
  pub(crate) name: String,
  pub(crate) line: String,
  pub(crate) place: usize,
}
