use xrf_definition::DefinitionEntry;

/// Least and greatest turn or slide of a joint about or along one axis, from its bind pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JointLimit {
  pub minimum: f32,
  pub maximum: f32,
}

impl JointLimit {
  /// Reads the limit at `path`, or `None` when there is none. One that is no two finite numbers, the least first, is
  /// left out, so that its axis is held.
  pub(crate) fn read(entry: &DefinitionEntry, path: &str) -> Option<Self> {
    let numbers: Vec<f32> = entry
      .list_texts(path)
      .iter()
      .map(|it| it.parse().ok().filter(|it: &f32| it.is_finite()))
      .collect::<Option<_>>()?;
    let [minimum, maximum] = numbers[..] else {
      return None;
    };

    (minimum <= maximum).then_some(Self { minimum, maximum })
  }
}
