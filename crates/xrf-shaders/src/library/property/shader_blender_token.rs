/// Entry of a token property's list: the value it selects and its label in the editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShaderBlenderToken {
  pub id: u32,
  pub label: String,
}
