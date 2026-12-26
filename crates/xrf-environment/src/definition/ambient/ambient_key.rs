use xrf_engine_target::XrayEngine;
use xrf_ltx::Section;

use crate::definition::ambient::ambient::Ambient;
use crate::section::EnvironmentSectionReader;
use crate::section::finding::EnvironmentRule;
use crate::section::key::declare_environment_keys;

declare_environment_keys! {
  /// The keys of an `ambients.ltx` section, `CEnvAmbient::load` (`xrEngine/Environment_misc.cpp`): the sounds and
  /// particles a keyframe names by `ambient`.
  pub enum AmbientKey {
    /// `sound_channels.ltx` sections in Call of Pripyat's spelling, which the vanilla engine prefers over the two older
    /// ones.
    SoundChannels = "sound_channels": List, vanilla: Conditional(List), extended: Required(List);
    /// The same sections in the pre-Clear Sky spelling.
    SndChannels = "snd_channels": List, vanilla: Conditional(List), extended: Unread;
    /// Shadow of Chernobyl's form. It only marks the ambient as its own sound channel: the engine plays the sounds of
    /// the `sound_channels.ltx` section of the ambient's name.
    Sounds = "sounds": List, vanilla: Conditional(List), extended: Unread;
    /// Seconds between effects, minimum then maximum, in place of the next two keys.
    EffectPeriod = "effect_period": Vector { least: 2, most: 2 }, vanilla: Conditional(Vector(&[0.0, 0.0])), extended: Unread;
    /// Seconds.
    MinEffectPeriod = "min_effect_period": Number,
      vanilla: Conditional(Number(0.0)), extended: Required(Number(0.0));
    /// Seconds.
    MaxEffectPeriod = "max_effect_period": Number,
      vanilla: Conditional(Number(0.0)), extended: Required(Number(0.0));
    /// `effects.ltx` sections.
    Effects = "effects": List, vanilla: Optional(List), extended: Required(List);
  }
}

impl AmbientKey {
  /// Reads one ambient and reports what its engine would refuse.
  pub(crate) fn read(reader: &mut EnvironmentSectionReader<'_>, name: &str, section: &Section) -> Ambient {
    let engine: XrayEngine = reader.get_engine();
    let ambient: Ambient = reader.read::<Self>(name, section);

    if engine == XrayEngine::Vanilla && !ambient.has(Self::EffectPeriod) {
      reader.require(&ambient, Self::MinEffectPeriod);
      reader.require(&ambient, Self::MaxEffectPeriod);
    }

    // `R_ASSERT(!m_sound_channels.empty() || !m_effects.empty())`, in both engines.
    if Self::list_channels(&ambient, engine).is_empty() && ambient.get_list(Self::Effects).is_empty() {
      let message: String = format!("{} has neither sound channels nor effects", reader.describe(name));

      reader.report(EnvironmentRule::Engine, name, None, message);
    }

    ambient
  }

  /// Returns the seconds between effects, minimum then maximum, `m_effect_period`.
  ///
  /// On the vanilla engine `effect_period` gives both where written, and either separate key overrides its half.
  /// Otherwise both come from the separate keys.
  pub fn get_effect_period(ambient: &Ambient, engine: XrayEngine) -> [f32; 2] {
    let mut period: [f32; 2] = if engine == XrayEngine::Vanilla && ambient.has(Self::EffectPeriod) {
      ambient.get_vector::<2>(Self::EffectPeriod, engine)
    } else {
      [
        ambient.get_number(Self::MinEffectPeriod, engine),
        ambient.get_number(Self::MaxEffectPeriod, engine),
      ]
    };

    if engine == XrayEngine::Vanilla && ambient.has(Self::EffectPeriod) {
      for (slot, key) in [(0, Self::MinEffectPeriod), (1, Self::MaxEffectPeriod)] {
        if ambient.has(key) {
          period[slot] = ambient.get_number(key, engine);
        }
      }
    }

    period
  }

  /// Lists the `sound_channels.ltx` sections the ambient plays: those in the spelling its engine reads, or the section
  /// of its own name for an ambient that is its own channel ([`Self::is_own_channel`]).
  pub fn list_channels(ambient: &Ambient, engine: XrayEngine) -> Vec<&str> {
    if Self::is_own_channel(ambient, engine) {
      return vec![ambient.name.as_str()];
    }

    let channels: &[String] = match engine {
      XrayEngine::Vanilla if !ambient.has(Self::SoundChannels) => ambient.get_list(Self::SndChannels),
      _ => ambient.get_list(Self::SoundChannels),
    };

    channels.iter().map(String::as_str).collect()
  }

  /// Returns whether the ambient is its own sound channel, as in Shadow of Chernobyl: it has `sounds` and neither
  /// channel list.
  ///
  /// Only the vanilla engine reads this form. `CEnvAmbient::load` reads the channel from the sound channels config
  /// under the ambient's name, not from the ambient's own section.
  pub fn is_own_channel(ambient: &Ambient, engine: XrayEngine) -> bool {
    engine == XrayEngine::Vanilla
      && ambient.has(Self::Sounds)
      && !ambient.has(Self::SoundChannels)
      && !ambient.has(Self::SndChannels)
  }
}
