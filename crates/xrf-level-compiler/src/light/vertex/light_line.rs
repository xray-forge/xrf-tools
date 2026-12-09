/// A straight line `b = a * scale + bias`, as `vfComputeLinearRegression` fits one and `simple_optimize` moves it: how a
/// placement's light term follows its model's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightLine {
  pub scale: f32,
  pub bias: f32,
}
