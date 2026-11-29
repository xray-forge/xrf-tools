/// How the loop took a step it was asked: from the tick it stood at, it ticks at its rate until `until` is published,
/// then holds still again. Its pace says it steps before this is answered.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoopStepTaken {
  pub from: u64,
  pub until: u64,
}
