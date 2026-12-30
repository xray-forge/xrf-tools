use std::ops::Bound;

use xrf_collections::OrderedMap;
use xrf_ltx::LtxValue;
use xrf_ltx_schema::{
  LtxSchema, LtxSchemaBounds, LtxSchemaField, LtxSchemaPresence, LtxSchemaScalar, LtxSchemaSet, LtxSchemaType,
};

use crate::rule::sound_rule::SoundRule;
use crate::settings::sound_settings::SoundSettings;

/// Schemas of the kinds `sound_preset` and `sound_rule`, and of the file beside a sound.
pub struct SoundSchemas;

impl SoundSchemas {
  /// Name of the schema of the file beside a sound. It governs no kind, since that file has no header.
  pub const SIDECAR: &'static str = "sound_sidecar";

  /// Creates the schemas. `LtxSchemaWriter` of `xrf-ltx-schema` writes them as a file.
  pub fn create() -> LtxSchemaSet {
    let mut schemas: LtxSchemaSet = LtxSchemaSet::default();

    schemas.insert(SoundSettings::PRESET_KIND, Self::describe_preset());
    schemas.insert(SoundRule::KIND, Self::describe_rule());
    schemas.insert(Self::SIDECAR, Self::describe_sidecar());

    schemas
  }

  fn describe_preset() -> LtxSchema {
    LtxSchema {
      kind: Some(String::from(SoundSettings::PRESET_KIND)),
      description: String::from("Settings that rules share by name. It has them all, those left out by default."),
      fields: Self::describe_settings(),
      ..LtxSchema::default()
    }
  }

  fn describe_rule() -> LtxSchema {
    let text = || LtxSchemaType::scalar(LtxSchemaScalar::String);
    let mut fields: OrderedMap<String, LtxSchemaField> = OrderedMap::from_iter([
      Self::describe_optional(
        "directory",
        text(),
        "Directory under 'sounds' that the rule is for, with those below it. A rule has either this or 'files'.",
      ),
      Self::describe_optional(
        "files",
        LtxSchemaType::List {
          items: Box::new(text()),
          min_items: Some(1),
          max_items: None,
        },
        "Sounds that the rule is for: paths under 'sounds' without the extension, where * stands for any characters \
         but a \\.",
      ),
    ]);

    fields.extend(Self::describe_override());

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
      fields: Self::describe_override(),
      ..LtxSchema::default()
    }
  }

  /// Describes a preset and the settings, all of which may be left out.
  fn describe_override() -> OrderedMap<String, LtxSchemaField> {
    let preset = Self::describe_optional(
      "preset",
      LtxSchemaType::Reference(String::from(SoundSettings::PRESET_KIND)),
      "Preset that has every setting left out here. Without one, they come from the next rule that fits.",
    );
    let settings = Self::describe_settings().into_iter().map(|(name, field)| {
      (
        name,
        LtxSchemaField {
          presence: LtxSchemaPresence::Optional,
          ..field
        },
      )
    });

    std::iter::once(preset).chain(settings).collect()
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
