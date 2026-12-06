/// How an object met a material.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MaterialContactKind {
  /// A footstep at `power`, X-Ray's step power from its motion (`CStepManager`): 1 a full step.
  Step { power: f32 },
  /// Leaving the ground in a jump.
  Jump,
  /// Touching ground after a fall at `speed` metres per second downwards.
  Landing { speed: f32 },
}
