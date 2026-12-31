use xrf_definition::DefinitionEntry;
use xrf_ltx::LtxValue;
use xrf_ltx_schema::{LtxSchema, LtxSchemaField};

use crate::clip_set::clip_layer::ClipLayer;
use crate::clip_set::clip_mark::ClipMark;
use crate::clip_set::clip_property::ClipProperty;
use crate::schema::part_schema::PartSchema;
use crate::schema::schema_field::SchemaField;
use crate::write::definition_text::DefinitionText;

/// Playback settings of one clip.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipDefinition {
  /// Name without the prefix of the set.
  pub name: String,
  pub is_looped: bool,
  /// Times faster than it is keyed that it plays.
  pub speed: f32,
  /// Seconds it takes to come in.
  pub blend_in: f32,
  /// Seconds that what it replaces takes to go out, or itself when it is a layer.
  pub blend_out: f32,
  /// Whether the feet stand still.
  pub is_idle: bool,
  /// Whether it keeps in step with the clip of another part of the body.
  pub is_synchronized: bool,
  /// Whether the root bone moves the whole object.
  pub has_root_motion: bool,
  /// Mask it moves, or `None` for the whole body.
  pub mask: Option<String>,
  pub layer: Option<ClipLayer>,
  pub marks: Vec<ClipMark>,
}

impl Default for ClipDefinition {
  /// Creates what a clip that no text describes does: it plays once on the whole body, without marks.
  fn default() -> Self {
    Self {
      name: String::new(),
      is_looped: false,
      speed: 1.0,
      blend_in: Self::DEFAULT_BLEND,
      blend_out: Self::DEFAULT_BLEND,
      is_idle: false,
      is_synchronized: false,
      has_root_motion: false,
      mask: None,
      layer: None,
      marks: Vec::new(),
    }
  }
}

impl ClipDefinition {
  /// Seconds that a clip which does not say takes to come and to go.
  const DEFAULT_BLEND: f32 = 0.25;

  pub(crate) const SCHEMA: &'static str = "clip_set.clip";

  /// Number of properties that [`Self::list_properties`] has.
  pub(crate) const PROPERTIES: usize = 7;

  pub(crate) fn describe() -> LtxSchema {
    // Each may be left out here, since the set has it then.
    Self::describe_shared(PartSchema::new(""), |field, _| field)
      .with(
        "layer_bone",
        SchemaField::optional(SchemaField::TEXT),
        "Makes the clip a layer, which plays over another clip on this bone and those below it, whatever the mask is. It \
         goes out as soon as it has come in, so it lasts as long as its two blends.",
      )
      .with(
        "layer_weight",
        SchemaField::defaulted(SchemaField::number(SchemaField::FROM_ZERO, None), "1"),
        "Weight of the layer over what is below it.",
      )
      .with(
        "marks",
        SchemaField::optional(SchemaField::list(SchemaField::part(ClipMark::SCHEMA), None)),
        "What happens in the clip, and when.",
      )
      .build()
  }

  /// Reads what a set says for all its clips. What the schema refuses is as if it were not written.
  pub(crate) fn read_shared(entry: &DefinitionEntry) -> Self {
    Self::default().read_over(entry, "")
  }

  /// Reads the clip `name` of a set whose clips play as `self` where they do not say otherwise.
  pub(crate) fn read_clip(&self, entry: &DefinitionEntry, name: &str) -> Self {
    let path: String = format!("clips.{name}.");

    Self {
      name: String::from(name),
      layer: ClipLayer::read(entry, &path),
      marks: ClipMark::read_list(entry, &format!("{path}marks")),
      ..self.read_over(entry, &path)
    }
  }

  /// Reads the fields that a clip and its set both have, whose paths start with `path`, over those of `self`.
  fn read_over(&self, entry: &DefinitionEntry, path: &str) -> Self {
    let read_text = |field: &str| entry.get_text(&format!("{path}{field}"));
    let read_switch = |field: &str| read_text(field)?.parse::<bool>().ok();
    let read_seconds = |field: &str| {
      read_text(field)?
        .parse::<f32>()
        .ok()
        .filter(|it| it.is_finite() && *it >= 0.0)
    };

    Self {
      name: self.name.clone(),
      is_looped: read_switch("loop").unwrap_or(self.is_looped),
      speed: read_seconds("speed").filter(|it| *it > 0.0).unwrap_or(self.speed),
      blend_in: read_seconds("blend_in").unwrap_or(self.blend_in),
      blend_out: read_seconds("blend_out").unwrap_or(self.blend_out),
      is_idle: read_switch("idle").unwrap_or(self.is_idle),
      is_synchronized: read_switch("synchronized").unwrap_or(self.is_synchronized),
      has_root_motion: read_switch("root_motion").unwrap_or(self.has_root_motion),
      mask: read_text("mask").map(String::from).or_else(|| self.mask.clone()),
      layer: None,
      marks: Vec::new(),
    }
  }

  /// Adds the fields that a clip and its set both have to `schema`, each as `present` makes it from an optional one and
  /// its name.
  pub(crate) fn describe_shared(
    schema: PartSchema,
    present: impl Fn(LtxSchemaField, &str) -> LtxSchemaField,
  ) -> PartSchema {
    let switch = || SchemaField::optional(SchemaField::SWITCH);
    let seconds = || SchemaField::optional(SchemaField::number(SchemaField::FROM_ZERO, Some("s")));

    [
      (
        "loop",
        switch(),
        "Whether it starts again at its end. It holds its last pose otherwise.",
      ),
      (
        "speed",
        SchemaField::optional(SchemaField::number(SchemaField::ABOVE_ZERO, None)),
        "Times faster than it is keyed that it plays.",
      ),
      (
        "mask",
        SchemaField::optional(SchemaField::TEXT),
        "Mask of the rig that the clip moves. It moves the whole body without one.",
      ),
      (
        "blend_in",
        seconds(),
        "Time the clip takes to come in, whatever its speed.",
      ),
      (
        "blend_out",
        seconds(),
        "Time that what the clip replaces takes to go out, or the clip itself when it is a layer.",
      ),
      (
        "idle",
        switch(),
        "Whether the feet stand still, so they stay in place while it blends with another such clip.",
      ),
      (
        "synchronized",
        switch(),
        "Whether it goes on from the moment that the clip of another part of the body is at, when both are marked so.",
      ),
      ("root_motion", switch(), "Whether the root bone moves the whole object."),
    ]
    .into_iter()
    .fold(schema, |schema, (name, field, description)| {
      schema.with(name, present(field, name), description)
    })
  }

  /// Returns the value of a shared field in a set that does not write it, or `None` where it has to or has no value.
  pub(crate) fn get_default(name: &str) -> Option<&'static str> {
    match name {
      "loop" | "idle" | "synchronized" | "root_motion" => Some("false"),
      "speed" => Some("1"),
      _ => None,
    }
  }

  /// Lists what a set can say for all its clips, always in one order.
  pub(crate) fn list_properties(&self) -> [ClipProperty; Self::PROPERTIES] {
    let flag = |name: &'static str, is_set: bool| ClipProperty {
      name,
      value: LtxValue::Text(is_set.to_string()),
    };
    let number = |name: &'static str, number: f32| ClipProperty {
      name,
      value: DefinitionText::create_number(number),
    };

    [
      flag("loop", self.is_looped),
      number("speed", self.speed),
      number("blend_in", self.blend_in),
      number("blend_out", self.blend_out),
      flag("idle", self.is_idle),
      flag("synchronized", self.is_synchronized),
      flag("root_motion", self.has_root_motion),
    ]
  }
}
