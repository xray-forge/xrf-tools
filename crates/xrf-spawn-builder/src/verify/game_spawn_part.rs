use xrf_collections::HashMap;

use crate::verify::game_spawn_difference::GameSpawnDifference;

/// One kind of thing two game spawns hold, of which to tell those that differ.
pub(crate) struct GameSpawnPart<'a, T> {
  pub(crate) name: &'static str,
  pub(crate) built: &'a [T],
  pub(crate) reference: &'a [T],
}

impl<T> GameSpawnPart<'_, T> {
  const ONLY_BUILT: &'static str = "only the built spawn holds it";
  const ONLY_REFERENCE: &'static str = "the built spawn lacks it";

  /// How the two stand, each thing against the one in its place, which its index names.
  pub(crate) fn compare_by_place(&self, compare: impl Fn(&T, &T) -> Option<String>) -> Option<GameSpawnDifference> {
    let mut differing = (0..self.built.len().max(self.reference.len())).filter_map(|index| {
      Self::compare_pair(self.built.get(index), self.reference.get(index), &compare)
        .map(|reason| format!("{index}: {reason}"))
    });

    self.summarize(&mut differing)
  }

  /// As [`Self::compare_by_place`], each thing against the one of its name; of those sharing one, the first against the
  /// first.
  pub(crate) fn compare_by_name(
    &self,
    get_name: impl Fn(&T) -> &str,
    compare: impl Fn(&T, &T) -> Option<String>,
  ) -> Option<GameSpawnDifference> {
    let mut named: HashMap<&str, Vec<&T>> = HashMap::new();

    for it in self.reference.iter().rev() {
      named.entry(get_name(it)).or_default().push(it);
    }

    let mut differing: Vec<String> = Vec::new();

    for it in self.built {
      let name: &str = get_name(it);
      let reference: Option<&T> = named.get_mut(name).and_then(Vec::pop);

      if let Some(reason) = Self::compare_pair(Some(it), reference, &compare) {
        differing.push(format!("{name}: {reason}"));
      }
    }

    let mut lacking: Vec<&str> = named
      .into_iter()
      .flat_map(|(name, left)| left.into_iter().map(move |_| name))
      .collect();

    lacking.sort_unstable();
    self.summarize(
      &mut differing.into_iter().chain(
        lacking
          .into_iter()
          .map(|name| format!("{name}: {}", Self::ONLY_REFERENCE)),
      ),
    )
  }

  fn compare_pair(
    built: Option<&T>,
    reference: Option<&T>,
    compare: impl Fn(&T, &T) -> Option<String>,
  ) -> Option<String> {
    match (built, reference) {
      (Some(built), Some(reference)) => compare(built, reference),
      (Some(_), None) => Some(String::from(Self::ONLY_BUILT)),
      (None, Some(_)) => Some(String::from(Self::ONLY_REFERENCE)),
      (None, None) => None,
    }
  }

  fn summarize(&self, differing: &mut dyn Iterator<Item = String>) -> Option<GameSpawnDifference> {
    let example: String = differing.next()?;

    Some(GameSpawnDifference {
      part: self.name,
      count: 1 + differing.count(),
      example,
    })
  }
}
