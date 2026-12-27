/// Parent that a section names before the engine has loaded it, which the engine refuses to start on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LtxLateParent {
  /// Config that holds the child's header.
  pub file: String,
  pub child: String,
  /// Parent as the header writes it.
  pub parent: String,
}
