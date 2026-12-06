/// Audio panel volume: category name as its setting names it (`music`) and level from 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct DeveloperVolume {
  pub name: String,
  pub value: f32,
}
