use xrf_game_config::ConfigReader;

/// How much a creature section remembers by each sense.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CreaturePerceptionConfig {
  /// Most subjects whose hits it remembers (`DynamicHitCount`); none for a section naming 0.
  pub(crate) hits: usize,
}

impl Default for CreaturePerceptionConfig {
  /// One hit, as `CHitMemoryManager::reload` takes for a section naming no count.
  fn default() -> Self {
    Self { hits: 1 }
  }
}

impl CreaturePerceptionConfig {
  /// The key naming how many hits are remembered.
  pub(crate) const HITS_KEY: &'static str = "DynamicHitCount";

  /// Reads a creature section, a count it lacks or mistypes left at X-Ray's default.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let fallback: Self = Self::default();

    Self {
      hits: section
        .read::<u32>(Self::HITS_KEY)
        .map_or(fallback.hits, |count| usize::try_from(count).unwrap_or(usize::MAX)),
    }
  }
}
