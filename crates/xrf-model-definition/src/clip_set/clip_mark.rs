use xrf_definition::DefinitionEntry;
use xrf_ltx::LtxValueField;
use xrf_ltx_schema::LtxSchema;

use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;
use crate::write::definition_text::DefinitionText;

/// Something that happens in a clip, or never does.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipMark {
  pub name: String,
  /// Start and end, as fractions of the time from the first frame to the last, or `None` when it never happens.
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
        "Start, as a fraction of the time from the clip's first frame to its last. A mark without a start and an end \
         says that it never happens in the clip.",
      )
      .with(
        "to",
        moment(),
        "End, as the same fraction. A mark with one of the two alone goes on from it, or up to it.",
      )
      .build()
  }

  /// Reads the marks in the list at `path`. One without a name is left out, which the schema reports.
  pub(crate) fn read_list(entry: &DefinitionEntry, path: &str) -> Vec<Self> {
    entry
      .list_numbers(path)
      .into_iter()
      .filter_map(|it| {
        let read_text = |field: &str| entry.get_text(&format!("{path}.{it}.{field}"));
        let read_moment = |field: &str| {
          read_text(field)?
            .parse::<f32>()
            .ok()
            .filter(|it| (0.0..=1.0).contains(it))
        };

        Some(Self {
          name: String::from(read_text("name")?),
          interval: match (read_moment("from"), read_moment("to")) {
            (None, None) => None,
            (from, to) => Some([from.unwrap_or(0.0), to.unwrap_or(1.0)]),
          },
        })
      })
      .collect()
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
