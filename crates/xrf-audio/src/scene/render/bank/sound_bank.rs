use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use xrf_collections::HashMap;

use crate::decode::decoded_sound::DecodedSound;
use crate::decode::sound_decoder::SoundDecoder;
use crate::decode::sound_format::SoundFormat;
use crate::scene::host::audio_asset_source::AudioAssetSource;
use crate::scene::render::bank::banked_sound::BankedSound;
use crate::scene::render::bank::sound_key::SoundKey;

/// Sounds of the scenes, keyed by source scope, reference and file version, and read off the control thread.
///
/// Sounds up to [`Self::DECODED_SECONDS`] are decoded once and shared; longer ones stream. Over its byte budget the
/// bank drops unheld sounds, least recently requested first.
pub(crate) struct SoundBank {
  sounds: HashMap<SoundKey, BankEntry>,
  loader: SoundLoader,
  /// Bytes the bank may hold before it drops unheld sounds.
  budget: usize,
  /// Bytes held now.
  size: usize,
  /// Number of requests so far, which dates the last request of each sound.
  asks: u64,
}

struct BankEntry {
  sound: BankedSound,
  asked: u64,
}

/// Thread the bank's reads run on.
enum SoundLoader {
  Thread {
    requests: Sender<SoundRequest>,
    loaded: Receiver<SoundLoaded>,
  },
  Inline,
}

struct SoundRequest {
  key: SoundKey,
  assets: Arc<dyn AudioAssetSource>,
}

struct SoundLoaded {
  key: SoundKey,
  sound: BankedSound,
}

impl SoundBank {
  /// Longest sound that is fully decoded; a longer one, such as music, is streamed.
  const DECODED_SECONDS: f64 = 15.0;

  /// Default budget in bytes: about 25 minutes of decoded mono at 44.1 kHz.
  const BUDGET: usize = 256 << 20;

  /// Creates a bank that reads on its own thread.
  pub(crate) fn threaded() -> Self {
    let (requests, received) = mpsc::channel::<SoundRequest>();
    let (sender, loaded) = mpsc::channel::<SoundLoaded>();
    let spawned = thread::Builder::new()
      .name(String::from("xrf-audio-load"))
      .spawn(move || {
        while let Ok(SoundRequest { key, assets }) = received.recv() {
          let sound: BankedSound = Self::load(assets.as_ref(), &key.reference);

          if sender.send(SoundLoaded { key, sound }).is_err() {
            return;
          }
        }
      });

    match spawned {
      Ok(_) => Self::with(SoundLoader::Thread { requests, loaded }, Self::BUDGET),
      Err(error) => {
        log::error!("The audio's loader could not start, sounds load on the control thread: {error}");

        Self::inline()
      }
    }
  }

  /// Creates a bank that reads during the request, for an offline session.
  pub(crate) fn inline() -> Self {
    Self::with(SoundLoader::Inline, Self::BUDGET)
  }

  /// Creates a bank that reads during the request, with a budget of `budget` bytes.
  #[cfg(test)]
  pub(crate) fn inline_within(budget: usize) -> Self {
    Self::with(SoundLoader::Inline, budget)
  }

  fn with(loader: SoundLoader, budget: usize) -> Self {
    Self {
      sounds: HashMap::new(),
      loader,
      budget,
      size: 0,
      asks: 0,
    }
  }

  /// Returns the bytes held now.
  #[cfg(test)]
  pub(crate) fn get_size(&self) -> usize {
    self.size
  }

  /// Returns the sound `reference` of `assets` in `scope`, reading it at its current file version on first request.
  pub(crate) fn get(
    &mut self,
    scope: &Arc<str>,
    assets: &Arc<dyn AudioAssetSource>,
    reference: &Arc<str>,
  ) -> BankedSound {
    let key: SoundKey = SoundKey {
      scope: Arc::clone(scope),
      reference: Arc::clone(reference),
      version: assets.get_sound_version(reference),
    };

    self.asks += 1;

    if let Some(entry) = self.sounds.get_mut(&key) {
      entry.asked = self.asks;

      return entry.sound.clone();
    }

    let sound: BankedSound = match &self.loader {
      SoundLoader::Inline => Self::load(assets.as_ref(), reference),
      SoundLoader::Thread { requests, .. } => {
        let request: SoundRequest = SoundRequest {
          key: key.clone(),
          assets: Arc::clone(assets),
        };

        match requests.send(request) {
          Ok(()) => BankedSound::Loading,
          Err(_) => BankedSound::Refused(String::from("The audio's loader has ended")),
        }
      }
    };

    self.insert(key, sound.clone());
    self.trim();

    sound
  }

  /// Takes the sounds read since the last call, and drops unheld ones over the budget.
  pub(crate) fn collect(&mut self) {
    if let SoundLoader::Thread { loaded, .. } = &self.loader {
      let received: Vec<SoundLoaded> = loaded.try_iter().collect();

      for SoundLoaded { key, sound } in received {
        if let BankedSound::Refused(reason) = &sound {
          log::warn!("Sound '{}' cannot be played: {reason}", key.reference);
        }

        self.insert(key, sound);
      }
    }

    self.trim();
  }

  fn insert(&mut self, key: SoundKey, sound: BankedSound) {
    let entry: BankEntry = BankEntry {
      asked: self.asks,
      sound,
    };

    self.size += entry.sound.get_size();

    if let Some(replaced) = self.sounds.insert(key, entry) {
      self.size -= replaced.sound.get_size();
    }
  }

  /// Drops unheld sounds, least recently requested first, until the bank is within its budget.
  fn trim(&mut self) {
    if self.size <= self.budget {
      return;
    }

    let mut unheld: Vec<SoundKey> = self
      .sounds
      .iter()
      .filter(|(_, entry)| entry.sound.is_unheld())
      .map(|(key, _)| key.clone())
      .collect();

    unheld.sort_unstable_by_key(|key| self.sounds[key].asked);

    for key in unheld {
      if self.size <= self.budget {
        break;
      }

      if let Some(entry) = self.sounds.remove(&key) {
        self.size -= entry.sound.get_size();
      }
    }
  }

  fn load(assets: &dyn AudioAssetSource, reference: &str) -> BankedSound {
    let bytes: Arc<[u8]> = match assets.read_sound(reference) {
      Ok(Some(bytes)) => Arc::from(bytes),
      Ok(None) => return BankedSound::Refused(String::from("The sound's file is missing")),
      Err(error) => return BankedSound::Refused(format!("The sound's file cannot be read: {error}")),
    };
    let decoder: SoundDecoder = match SoundDecoder::open(Arc::clone(&bytes)) {
      Ok(decoder) => decoder,
      Err(error) => return BankedSound::Refused(format!("The sound cannot be decoded: {error}")),
    };
    let format: SoundFormat = decoder.get_format();

    if format.get_duration().as_secs_f64() > Self::DECODED_SECONDS {
      return BankedSound::Streamed { bytes, format };
    }

    match DecodedSound::decode_from(decoder) {
      Ok(sound) => BankedSound::Decoded(Arc::new(sound)),
      Err(error) => BankedSound::Refused(format!("The sound cannot be decoded: {error}")),
    }
  }
}
