/// One motion a pose plays on its partition, by name, beside the motion played in its place where the skeleton lacks
/// it (a death motion's kind fallback), as a creature's recorded motion names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoseClip<'a> {
  pub name: &'a str,
  pub fallback: Option<&'a str>,
}
