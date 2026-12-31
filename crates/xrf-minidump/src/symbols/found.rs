/// File found for a module, with whether another build's was passed over.
pub(crate) struct Found<T> {
  pub(crate) file: Option<T>,
  pub(crate) is_mismatched: bool,
}
