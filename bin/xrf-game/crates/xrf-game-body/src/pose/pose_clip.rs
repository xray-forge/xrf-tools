/// Motion that a pose plays on its partition, by name, and the fallback motion for a skeleton that lacks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoseClip<'a> {
  pub name: &'a str,
  pub fallback: Option<&'a str>,
}
