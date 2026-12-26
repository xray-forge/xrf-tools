/// Kind of an object's contact with a material.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MaterialContactKind {
  /// Footstep at `power`, X-Ray's step power of the motion (`CStepManager`), where 1 is a full step.
  Step { power: f32 },
  /// Jump off the ground.
  Jump,
  /// Landing after a fall at `speed` metres a second downwards.
  Landing { speed: f32 },
}
