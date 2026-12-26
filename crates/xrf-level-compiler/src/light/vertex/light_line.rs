/// Line `b = a * scale + bias` that maps a model's light term to a placement's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightLine {
  pub scale: f32,
  pub bias: f32,
}
