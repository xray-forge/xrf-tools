use xrf_ltx::{Ltx, Section};

use crate::config::weapon_sound_variant::WeaponSoundVariant;

/// A firearm's sound line as `HUD_SOUND_COLLECTION_LAYERED::LoadSound` reads it: layers that all play at once, each
/// playing one of its variants. A line naming a section takes that section's `snd_1_layer`, `snd_2_layer` and on as its
/// layers; any other is its one layer. A layer's variants are its key, then the key followed by 1, 2 and on.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponSound {
  pub layers: Vec<Vec<WeaponSoundVariant>>,
}

impl WeaponSound {
  const LAYER_PREFIX: &'static str = "snd_";
  const LAYER_SUFFIX: &'static str = "_layer";

  /// Reads line `key` of section `section` in `ltx`; `None` where the section lacks it or no layer has a sound.
  pub fn read(ltx: &Ltx, (section, key): (&str, &str)) -> Option<Self> {
    let line: &str = ltx.section(section)?.get(key)?;
    let first: &str = Self::get_item(line, 0).unwrap_or_default();
    let layers: Vec<Vec<WeaponSoundVariant>> = match ltx.section(first) {
      Some(layered) => (1..)
        .map(|layer: usize| format!("{}{layer}{}", Self::LAYER_PREFIX, Self::LAYER_SUFFIX))
        .map_while(|layer: String| {
          layered
            .get(&layer)
            .is_some()
            .then(|| Self::read_variants(layered, &layer))
        })
        .collect(),
      None => ltx
        .section(section)
        .map(|own: &Section| vec![Self::read_variants(own, key)])
        .unwrap_or_default(),
    };
    let layers: Vec<Vec<WeaponSoundVariant>> = layers.into_iter().filter(|layer| !layer.is_empty()).collect();

    (!layers.is_empty()).then_some(Self { layers })
  }

  /// Reads `key` and each numbered key after it while `section` holds them, skipping lines naming no sound.
  fn read_variants(section: &Section, key: &str) -> Vec<WeaponSoundVariant> {
    let mut variants: Vec<WeaponSoundVariant> = Vec::new();
    let mut name: String = String::from(key);
    let mut index: u32 = 0;

    while let Some(line) = section.get(&name) {
      if let Some(variant) = Self::read_variant(line) {
        variants.push(variant);
      }

      index += 1;
      name = format!("{key}{index}");
    }

    variants
  }

  fn read_variant(line: &str) -> Option<WeaponSoundVariant> {
    let reference: &str = Self::get_item(line, 0).filter(|reference| !reference.is_empty())?;
    let volume: f32 = Self::get_item(line, 1)
      .filter(|volume| !volume.is_empty())
      .and_then(|volume| volume.parse().ok())
      .unwrap_or(1.0);

    Some(WeaponSoundVariant {
      reference: String::from(reference),
      volume,
    })
  }

  /// Comma item `index` of `line`, trimmed, as `_GetItem` takes it.
  fn get_item(line: &str, index: usize) -> Option<&str> {
    line.split(',').nth(index).map(str::trim)
  }
}
