/// One volume as the audio panel shows and sets it: the category's name, as its setting names it (`music`), and how
/// loud it plays, from 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct DeveloperVolume {
  pub name: String,
  pub value: f32,
}
