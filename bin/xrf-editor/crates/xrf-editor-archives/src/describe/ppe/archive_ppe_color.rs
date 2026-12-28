use serde::Serialize;
use xray_ppe::PpeNamedColor;

use crate::describe::animation::ArchiveAnimationChannel;

/// One colour parameter of an effect, with its three channels.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePpeColor {
  pub name: String,
  /// `m_fBase`, stored before the envelopes and never read at runtime: `update` builds the colour from the channels
  /// alone.
  pub base: f32,
  /// Number of keys in all three channels.
  pub keys: usize,
  /// Duration of the longest channel in seconds, which counts towards the effect's length.
  pub length_seconds: f32,
  pub channels: Vec<ArchiveAnimationChannel>,
}

impl ArchivePpeColor {
  /// Describes every colour of an effect under the name the format gives it.
  pub fn of_all<'a>(colors: impl IntoIterator<Item = PpeNamedColor<'a>>) -> Vec<Self> {
    colors.into_iter().map(Self::of).collect()
  }

  /// Describes one colour.
  fn of(PpeNamedColor { name, color }: PpeNamedColor<'_>) -> Self {
    Self {
      name: name.to_owned(),
      base: color.base,
      keys: color.get_keys_count(),
      length_seconds: color.get_length_seconds(),
      channels: ArchiveAnimationChannel::of_all(color.get_channels()),
    }
  }
}

#[cfg(test)]
mod tests {
  use xray_animation_envelope::{AnimationEnvelope, AnimationKey};
  use xray_ppe::{PpeColor, PpeNamedColor};

  use super::ArchivePpeColor;

  fn envelope(times: &[f32]) -> AnimationEnvelope {
    AnimationEnvelope {
      keys: times
        .iter()
        .map(|time| AnimationKey {
          value: 1.0,
          time: *time,
          ..AnimationKey::default()
        })
        .collect(),
      ..AnimationEnvelope::default()
    }
  }

  fn color(base: f32) -> PpeColor {
    PpeColor {
      base,
      red: envelope(&[0.0, 2.0]),
      green: envelope(&[0.0, 5.0]),
      blue: envelope(&[]),
    }
  }

  #[test]
  fn a_colour_names_each_of_the_three_channels_the_engine_assembles_it_from() {
    let colors: Vec<ArchivePpeColor> = ArchivePpeColor::of_all([PpeNamedColor {
      name: "base color",
      color: &color(0.5),
    }]);

    assert_eq!(colors.len(), 1);
    assert_eq!(colors[0].name, "base color");
    assert_eq!(
      colors[0]
        .channels
        .iter()
        .map(|channel| channel.name.as_str())
        .collect::<Vec<_>>(),
      vec!["red", "green", "blue"]
    );
  }

  #[test]
  fn a_colour_is_as_long_as_its_longest_channel_and_counts_every_key() {
    // The engine's `get_keys_count` counts red alone, which would give 2 here rather than 4.
    let colors: Vec<ArchivePpeColor> = ArchivePpeColor::of_all([PpeNamedColor {
      name: "base color",
      color: &color(0.5),
    }]);

    assert_eq!(colors[0].length_seconds, 5.0);
    assert_eq!(colors[0].keys, 4);
  }

  #[test]
  fn the_unread_base_is_carried_rather_than_dropped() {
    // Every effect stores the base, although the engine never reads it.
    let colors: Vec<ArchivePpeColor> = ArchivePpeColor::of_all([PpeNamedColor {
      name: "base color",
      color: &color(0.25),
    }]);

    assert_eq!(colors[0].base, 0.25);
  }
}
