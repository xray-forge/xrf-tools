use std::ptr;

use crate::schema::definition_schema::DefinitionSchema;
use crate::schema::definition_shape::DefinitionShape;

/// A part of a kind that a page describes once, however many fields hold it.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionPageSection {
  pub(crate) schema: &'static DefinitionSchema,
  /// Every path found to hold it, the first the one its header is shown by; empty at the definition itself.
  pub(crate) paths: Vec<String>,
  /// Whether it is a list's record.
  pub(crate) is_record: bool,
}

impl DefinitionPageSection {
  /// Lists the sections of `schema` in the order its fields name them, each before the parts it holds.
  pub(crate) fn list(schema: &'static DefinitionSchema) -> Vec<Self> {
    let mut sections: Vec<Self> = Vec::new();

    Self::collect(schema, String::new(), false, &mut sections);

    sections
  }

  /// Returns the section of `sections` describing `schema`.
  pub(crate) fn find<'s>(sections: &'s [Self], schema: &'static DefinitionSchema) -> Option<&'s Self> {
    sections.iter().find(|section| ptr::eq(section.schema, schema))
  }

  /// Returns the path its header is shown by.
  pub(crate) fn get_path(&self) -> &str {
    self.paths.first().map_or("", String::as_str)
  }

  fn collect(schema: &'static DefinitionSchema, path: String, is_record: bool, sections: &mut Vec<Self>) {
    if let Some(section) = sections.iter_mut().find(|section| ptr::eq(section.schema, schema)) {
      section.paths.push(path);

      return;
    }

    let prefix: String = match (path.is_empty(), is_record) {
      (true, _) => String::new(),
      (false, false) => format!("{path}."),
      (false, true) => format!("{path}.1."),
    };

    sections.push(Self {
      schema,
      paths: vec![path],
      is_record,
    });

    for field in &schema.fields {
      match field.shape {
        DefinitionShape::Value(_) | DefinitionShape::List(_) => {}
        DefinitionShape::Part(part) => Self::collect(part(), format!("{prefix}{}", field.name), false, sections),
        DefinitionShape::Records(record) => Self::collect(record(), format!("{prefix}{}", field.name), true, sections),
      }
    }
  }
}
