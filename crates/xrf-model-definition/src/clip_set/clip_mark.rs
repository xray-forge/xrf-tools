use xrf_ltx::LtxValueField;
use xrf_ltx_schema::LtxSchema;

use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;
use crate::write::definition_text::DefinitionText;

/// Something that happens in a clip, or never does.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipMark {
  pub name: String,
  /// Start and end, as fractions of the clip's length, or `None` when it never happens.
  pub interval: Option<[f32; 2]>,
}

impl ClipMark {
  pub(crate) const SCHEMA: &'static str = "clip_set.mark";

  pub(crate) fn describe() -> LtxSchema {
    let moment = || SchemaField::optional(SchemaField::number(SchemaField::FRACTION, None));

    PartSchema::new("")
      .with(
        "name",
        SchemaField::required(SchemaField::TEXT),
        "What it marks, such as a foot on the ground. Several may have one name.",
      )
      .with(
        "from",
        moment(),
        "Start, as a fraction of the clip's length. A mark without a start and an end says that it never happens in the \
         clip.",
      )
      .with("to", moment(), "End, as a fraction of the clip's length.")
      .build()
  }

  pub(crate) fn list_fields(&self) -> Vec<LtxValueField> {
    let interval = self.interval.iter().flat_map(|interval| {
      ["from", "to"]
        .into_iter()
        .zip(interval)
        .map(|(name, moment)| DefinitionText::create_field(name, DefinitionText::create_number(*moment)))
    });

    std::iter::once(DefinitionText::create_field(
      "name",
      DefinitionText::create_text(&self.name),
    ))
    .chain(interval)
    .collect()
  }
}
