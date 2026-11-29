/// The text typed into one of a panel's fields while it has the keyboard, by the key naming the field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DeveloperDraft {
  pub key: String,
  pub text: String,
}
