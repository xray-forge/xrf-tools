/// Least and greatest turn or slide of a joint about or along one axis, from its bind pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JointLimit {
  pub minimum: f32,
  pub maximum: f32,
}
