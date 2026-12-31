/// Two rules, by name, that fit a sound equally well, where the order of the names alone decides a setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SoundRuleTie<'a> {
  pub winner: &'a str,
  pub loser: &'a str,
}
