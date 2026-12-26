/// Labels of a pass that runs after a view's temporal resolve and of the still jittered texture it reads.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct JitteredRead {
  pub pass: String,
  pub texture: String,
}
