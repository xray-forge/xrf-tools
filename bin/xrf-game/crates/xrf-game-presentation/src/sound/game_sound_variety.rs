use xrf_collections::HashMap;
use xrf_random::{RandomAddress, RandomStream};

/// Differences between one play of a sound and the next: the recording of each layer, the pitch and the volume.
///
/// It is heard and never simulated, so its draws are apart from the game's.
#[derive(Debug)]
pub(crate) struct GameSoundVariety {
  random: RandomStream,
  /// Index of the recording last played, by the name of the sound and the index of the layer.
  last: HashMap<String, Vec<Option<usize>>>,
}

impl GameSoundVariety {
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("sound.variety");

  pub(crate) fn new() -> Self {
    Self {
      random: RandomStream::new(
        0,
        RandomAddress {
          domain: Self::RANDOM_DOMAIN,
          ..RandomAddress::default()
        },
      ),
      last: HashMap::new(),
    }
  }

  /// Picks one of `files`, the recordings of the layer at `index` of `sound`. The one played last is not played again
  /// while there is another.
  pub(crate) fn pick<'a>(&mut self, sound: &str, index: usize, files: &'a [String]) -> Option<&'a String> {
    if !self.last.contains_key(sound) {
      self.last.insert(String::from(sound), Vec::new());
    }

    let layers: &mut Vec<Option<usize>> = self.last.get_mut(sound)?;

    if layers.len() <= index {
      layers.resize(index + 1, None);
    }

    let picked: usize = match layers[index] {
      Some(last) if files.len() > 1 => {
        let other: usize = Self::draw_below(&mut self.random, files.len() - 1);

        if other < last { other } else { other + 1 }
      }
      _ => Self::draw_below(&mut self.random, files.len()),
    };

    layers[index] = Some(picked);

    files.get(picked)
  }

  /// Returns a factor up to `variation` below or above one.
  pub(crate) fn vary(&mut self, variation: f32) -> f32 {
    if variation == 0.0 {
      return 1.0;
    }

    1.0 + variation * (self.random.next_f32() * 2.0 - 1.0)
  }

  #[expect(clippy::cast_possible_truncation, reason = "the draw is below a `usize`")]
  fn draw_below(random: &mut RandomStream, count: usize) -> usize {
    random.below(count as u64) as usize
  }
}
