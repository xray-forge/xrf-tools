/// Text typed into a panel field while focused, keyed by the field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DevtoolsDraft {
  pub key: String,
  pub text: String,
}
