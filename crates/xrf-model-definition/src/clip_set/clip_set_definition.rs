use std::ops::Bound;

use xrf_collections::BTreeMap;
use xrf_definition::DefinitionEntry;
use xrf_ltx::{LtxValue, LtxValueField};
use xrf_ltx_schema::{LtxSchema, LtxSchemaBounds, LtxSchemaField, LtxSchemaPresence};

use crate::clip_set::clip_definition::ClipDefinition;
use crate::clip_set::clip_layer::ClipLayer;
use crate::clip_set::clip_property::ClipProperty;
use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;
use crate::write::definition_text::DefinitionText;

/// Clips of one glTF file and how they play.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipSetDefinition {
  /// Path of the glTF file from the root of the game data.
  pub source: String,
  /// Start of the name of each clip in the glTF file.
  pub prefix: String,
  /// Keys a second.
  pub rate: f32,
  /// Every clip of the file.
  pub clips: Vec<ClipDefinition>,
}

impl ClipSetDefinition {
  /// Kind in the header of the definition.
  pub const KIND: &'static str = "clip_set";
  /// Keys a second of a set that does not say.
  pub const DEFAULT_RATE: f32 = 30.0;
  /// Least and most keys a second. A clip of a rate near zero would have no end.
  const RATES: [f32; 2] = [1.0, 1000.0];
  /// Part with the clips that differ from their set.
  pub(crate) const CLIPS: &'static str = "clips";

  pub(crate) fn describe() -> LtxSchema {
    let [min, max] = Self::RATES.map(|it| Bound::Included(it.into()));
    let schema: PartSchema = PartSchema::new(
      "Clips of one glTF file and how they play. A field of the set holds for each of its clips that does not write its \
       own.",
    )
    .of_kind(Self::KIND)
    .with(
      "source",
      SchemaField::required(SchemaField::TEXT),
      "Path of the glTF file with the clips from the root of the game data.",
    )
    .with(
      "prefix",
      SchemaField::optional(SchemaField::TEXT),
      "Start of the name of each clip in the glTF file, which is left out everywhere else. Of several sets of one file, \
       the one with the longest prefix that fits has the clip.",
    )
    .with(
      "rate",
      SchemaField::defaulted(
        SchemaField::number(LtxSchemaBounds { min, max }, Some("keys a second")),
        &Self::DEFAULT_RATE.to_string(),
      ),
      "Rate the clips are keyed at. Every key of a moving bone falls on it.",
    );

    ClipDefinition::describe_shared(schema, Self::describe_present)
      .with(
        Self::CLIPS,
        SchemaField::optional(SchemaField::map(SchemaField::part(ClipDefinition::SCHEMA))),
        "Clips that differ from their set, each by its name without the prefix. A clip that is not here plays as its set \
         says.",
      )
      .build()
  }

  /// Reads the rate of the set in `entry`, the default for one that the schema refuses.
  pub fn read_rate(entry: &DefinitionEntry) -> f32 {
    let [min, max] = Self::RATES;

    entry
      .get_text("rate")
      .and_then(|it| it.parse().ok())
      .filter(|it: &f32| (min..=max).contains(it))
      .unwrap_or(Self::DEFAULT_RATE)
  }

  /// Returns whether `group`, as a model names what it plays, stands for the set `name`: it is that name, or its start
  /// up to a dot.
  pub fn is_in_group(name: &str, group: &str) -> bool {
    name
      .strip_prefix(group)
      .is_some_and(|it| it.is_empty() || it.starts_with('.'))
  }

  /// Makes a field that a clip may leave out one that its set has: by its default, or else because it must be written.
  fn describe_present(mut field: LtxSchemaField, name: &str) -> LtxSchemaField {
    field.presence = match (name, ClipDefinition::get_default(name)) {
      // Without one the whole body moves.
      ("mask", _) => LtxSchemaPresence::Optional,
      (_, Some(default)) => LtxSchemaPresence::Default(LtxValue::Text(String::from(default))),
      (_, None) => LtxSchemaPresence::Required,
    };

    field
  }

  /// Appends the definition to a file under `name`: what most clips share as fields of the set, and of each clip only
  /// what it does otherwise.
  pub fn write(&self, name: &str, text: &mut DefinitionText) {
    let shared: Vec<ClipProperty> = self.find_shared();
    let mask: Option<&str> = self.find_mask();

    text.push_header(Self::KIND, name, "");
    text.push_field("source", &DefinitionText::create_text(&self.source));
    text.push_field("prefix", &DefinitionText::create_text(&self.prefix));
    text.push_field("rate", &DefinitionText::create_number(self.rate));

    if let Some(mask) = mask {
      text.push_field("mask", &DefinitionText::create_text(mask));
    }

    for property in shared.iter().filter(|it| !it.is_default()) {
      text.push_field(property.name, &property.value);
    }

    let mut has_header: bool = false;

    for clip in &self.clips {
      let fields: Vec<LtxValueField> = Self::list_own_fields(clip, &shared, mask);

      if fields.is_empty() && clip.marks.is_empty() {
        continue;
      }

      if !std::mem::replace(&mut has_header, true) {
        text.push_header(Self::KIND, name, Self::CLIPS);
      }

      text.push_record(&clip.name, fields);

      for (index, mark) in clip.marks.iter().enumerate() {
        text.push_record(&format!("{}.marks.{}", clip.name, index + 1), mark.list_fields());
      }
    }
  }

  /// Lists the fields that `clip` does not take from its set.
  fn list_own_fields(clip: &ClipDefinition, shared: &[ClipProperty], mask: Option<&str>) -> Vec<LtxValueField> {
    let mut fields: Vec<LtxValueField> = Vec::new();

    if let Some(ClipLayer { bone, weight }) = &clip.layer {
      fields.push(DefinitionText::create_field(
        "layer_bone",
        DefinitionText::create_text(bone),
      ));

      if *weight != 1.0 {
        fields.push(DefinitionText::create_field(
          "layer_weight",
          DefinitionText::create_number(*weight),
        ));
      }
    }

    if let Some(own) = clip.mask.as_deref().filter(|it| Some(*it) != mask) {
      fields.push(DefinitionText::create_field("mask", DefinitionText::create_text(own)));
    }

    fields.extend(
      clip
        .list_properties()
        .into_iter()
        .zip(shared)
        .filter(|(own, shared)| own.value != shared.value)
        .map(|(own, _)| DefinitionText::create_field(own.name, own.value)),
    );

    fields
  }

  /// Finds the commonest value of each property, or the smallest text of those that are as common.
  fn find_shared(&self) -> Vec<ClipProperty> {
    let clips: Vec<[ClipProperty; ClipDefinition::PROPERTIES]> =
      self.clips.iter().map(ClipDefinition::list_properties).collect();

    (0..ClipDefinition::PROPERTIES)
      .filter_map(|index| {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();

        for clip in &clips {
          *counts.entry(clip[index].value.to_string()).or_default() += 1;
        }

        let most: usize = counts.values().copied().max()?;
        let (text, _) = counts.into_iter().find(|(_, count)| *count == most)?;

        Some(ClipProperty {
          value: LtxValue::Text(text),
          ..clips.first()?[index].clone()
        })
      })
      .collect()
  }

  /// Finds the mask that every clip but the layers has. A clip cannot undo the mask of its set, so one for most of them
  /// is no use.
  fn find_mask(&self) -> Option<&str> {
    let mut masks = self
      .clips
      .iter()
      .filter(|it| it.layer.is_none())
      .map(|it| it.mask.as_deref());
    let first: &str = masks.next()??;

    masks.all(|it| it == Some(first)).then_some(first)
  }
}
