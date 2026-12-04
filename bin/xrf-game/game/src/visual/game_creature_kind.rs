/// How a creature's cycles are named and played: a stalker's legs, torso and head on partitions of their own, or a
/// monster's whole body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameCreatureKind {
  Stalker,
  Monster,
}
