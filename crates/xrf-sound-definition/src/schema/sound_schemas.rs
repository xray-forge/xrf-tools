use std::ops::Bound;

use xrf_collections::OrderedMap;
use xrf_ltx::LtxValue;
use xrf_ltx_schema::{
  LtxSchema, LtxSchemaBounds, LtxSchemaField, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaSet, LtxSchemaType,
};

use crate::rule::sound_rule::SoundRule;
use crate::settings::sound_settings::SoundSettings;
use crate::sound::sound_definition::SoundDefinition;

/// Schemas of the kinds `sound`, `sound_preset` and `sound_rule`, and of the file beside a sound.
pub struct SoundSchemas;

impl SoundSchemas {
  /// Name of the schema of the file beside a sound. It governs no kind, since that file has no header.
  pub const SIDECAR: &'static str = "sound_sidecar";
  /// Name of the schema of a sound's layer.
  const LAYER: &'static str = "sound_layer";
  const RULE_PRESET: &'static str =
    "Preset that has every setting left out here. Without one, they come from the next rule that fits.";

  /// Creates the schemas. `LtxSchemaWriter` of `xrf-ltx-schema` writes them as a file.
  pub fn create() -> LtxSchemaSet {
    let mut schemas: LtxSchemaSet = LtxSchemaSet::default();

    schemas.insert(SoundDefinition::KIND, Self::describe_sound());
    schemas.insert(Self::LAYER, Self::describe_layer());
    schemas.insert(SoundSettings::PRESET_KIND, Self::describe_preset());
    schemas.insert(SoundRule::KIND, Self::describe_rule());
    schemas.insert(Self::SIDECAR, Self::describe_sidecar());

    schemas
  }

  fn describe_sound() -> LtxSchema {
    let mut fields: OrderedMap<String, LtxSchemaField> = OrderedMap::from_iter([
      Self::describe_optional(
        "files",
        Self::list_texts(),
        "Recordings: full paths, such as sounds\\weapons\\shot.ogg. Each play takes one of them. A sound has these, \
         'layers' or both.",
      ),
      Self::describe_optional(
        "layers",
        LtxSchemaType::Map {
          keys: None,
          values: Box::new(LtxSchemaType::Schema(String::from(Self::LAYER))),
        },
        "Layers that play together with 'files' and with each other, each under a name of its own.",
      ),
    ]);

    fields.extend(Self::describe_override(
      "Preset that has every setting left out here and in the layers.",
    ));
    fields.extend([
      // A change by the whole pitch would stop the recording.
      Self::describe_variation(
        "pitch_variation",
        Bound::Excluded(1.0),
        "Largest change of the pitch at each play, up or down: 0.03 for 3%.",
      ),
      Self::describe_variation(
        "volume_variation",
        Bound::Included(1.0),
        "Largest change of the volume at each play, up or down: 0.1 for 10%.",
      ),
    ]);

    LtxSchema {
      kind: Some(String::from(SoundDefinition::KIND)),
      description: String::from("Sound that other definitions name: its recordings and how they play."),
      fields,
      ..LtxSchema::default()
    }
  }

  fn describe_layer() -> LtxSchema {
    let files: LtxSchemaField = LtxSchemaField {
      description: String::from(
        "Recordings: full paths, such as sounds\\weapons\\shot.ogg. Each play takes one of them.",
      ),
      ..LtxSchemaField::new(Self::list_texts(), LtxSchemaPresence::Required)
    };
    // Creatures hear a sound as a whole, so a layer has no distance for them.
    let settings = Self::describe_optional_settings().filter(|(name, _)| name != "noise_distance");

    LtxSchema {
      description: String::from("Layer of a sound. A setting left out here is the sound's."),
      fields: std::iter::once((String::from("files"), files))
        .chain(settings)
        .collect(),
      ..LtxSchema::default()
    }
  }

  fn describe_preset() -> LtxSchema {
    LtxSchema {
      kind: Some(String::from(SoundSettings::PRESET_KIND)),
      description: String::from(
        "Settings that sounds and rules share by name. It has them all, those left out by default.",
      ),
      fields: Self::describe_settings(),
      ..LtxSchema::default()
    }
  }

  fn describe_rule() -> LtxSchema {
    let mut fields: OrderedMap<String, LtxSchemaField> = OrderedMap::from_iter([
      Self::describe_optional(
        "directory",
        LtxSchemaType::scalar(LtxSchemaScalar::String),
        "Directory under 'sounds' that the rule is for, with those below it. A rule has either this or 'files'.",
      ),
      Self::describe_optional(
        "files",
        Self::list_texts(),
        "Sounds that the rule is for: paths under 'sounds' without the extension, where * stands for any characters \
         but a \\.",
      ),
    ]);

    fields.extend(Self::describe_override(Self::RULE_PRESET));

    LtxSchema {
      kind: Some(String::from(SoundRule::KIND)),
      description: String::from("Settings of the sounds that a path fits. The closest fit wins for each setting."),
      fields,
      ..LtxSchema::default()
    }
  }

  fn describe_sidecar() -> LtxSchema {
    LtxSchema {
      description: String::from("Settings of the sound that the file stands beside, before those of any rule."),
      fields: Self::describe_override(Self::RULE_PRESET),
      ..LtxSchema::default()
    }
  }

  /// Describes a preset, as `preset` tells it, and the settings, all of which may be left out.
  fn describe_override(preset: &str) -> OrderedMap<String, LtxSchemaField> {
    let preset = Self::describe_optional(
      "preset",
      LtxSchemaType::Reference(String::from(SoundSettings::PRESET_KIND)),
      preset,
    );

    std::iter::once(preset)
      .chain(Self::describe_optional_settings())
      .collect()
  }

  /// Describes the settings, all of which may be left out and then have no value.
  fn describe_optional_settings() -> impl Iterator<Item = (String, LtxSchemaField)> {
    Self::describe_settings().into_iter().map(|(name, field)| {
      (
        name,
        LtxSchemaField {
          presence: LtxSchemaPresence::Optional,
          ..field
        },
      )
    })
  }

  /// Describes the field `name`, a part of a whole that is at most `max` and zero by default.
  fn describe_variation(name: &str, max: Bound<f64>, description: &str) -> (String, LtxSchemaField) {
    let value: LtxSchemaType = LtxSchemaType::Scalar {
      scalar: LtxSchemaScalar::F32,
      bounds: LtxSchemaBounds {
        min: Bound::Included(0.0),
        max,
      },
      unit: None,
    };

    (
      String::from(name),
      LtxSchemaField {
        description: String::from(description),
        ..LtxSchemaField::new(value, LtxSchemaPresence::Default(LtxValue::Text(String::from("0"))))
      },
    )
  }

  /// Creates the type of a list of at least one path.
  fn list_texts() -> LtxSchemaType {
    LtxSchemaType::List {
      items: Box::new(LtxSchemaType::scalar(LtxSchemaScalar::String)),
      min_items: Some(1),
      max_items: None,
    }
  }

  /// Describes the field `name`, which may be left out and then has no value.
  fn describe_optional(name: &str, value: LtxSchemaType, description: &str) -> (String, LtxSchemaField) {
    (
      String::from(name),
      LtxSchemaField {
        description: String::from(description),
        ..LtxSchemaField::new(value, LtxSchemaPresence::Optional)
      },
    )
  }

  /// Describes the settings, each with its default.
  fn describe_settings() -> OrderedMap<String, LtxSchemaField> {
    let SoundSettings {
      min_distance,
      max_distance,
      volume,
      noise_distance,
      is_occluded,
    } = SoundSettings::default();
    let number = |unit: Option<&str>| LtxSchemaType::Scalar {
      scalar: LtxSchemaScalar::F32,
      bounds: LtxSchemaBounds {
        min: Bound::Included(0.0),
        max: Bound::Unbounded,
      },
      unit: unit.map(String::from),
    };
    let metres = || number(Some("metres"));

    [
      (
        "min_distance",
        metres(),
        min_distance.to_string(),
        "Distance up to which it plays at full volume.",
      ),
      (
        "max_distance",
        metres(),
        max_distance.to_string(),
        "Distance from which it is silent.",
      ),
      (
        "volume",
        number(None),
        volume.to_string(),
        "Factor on the volume of the recording.",
      ),
      (
        "noise_distance",
        metres(),
        noise_distance.to_string(),
        "Distance up to which creatures hear it.",
      ),
      (
        "is_occluded",
        LtxSchemaType::scalar(LtxSchemaScalar::Bool),
        is_occluded.to_string(),
        "Whether walls muffle it.",
      ),
    ]
    .into_iter()
    .map(|(name, value, default, description)| {
      (
        String::from(name),
        LtxSchemaField {
          description: String::from(description),
          ..LtxSchemaField::new(value, LtxSchemaPresence::Default(LtxValue::Text(default)))
        },
      )
    })
    .collect()
  }
}
