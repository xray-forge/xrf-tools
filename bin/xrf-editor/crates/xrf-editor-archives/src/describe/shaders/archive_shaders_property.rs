use serde::Serialize;
use xray_shaders::{ShaderBlenderProperty, ShaderBlenderPropertyKind, ShaderBlenderPropertyValue, ShaderBlenderToken};
use xrf_vfs::XrayAssetType;

use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;

/// First character of an engine slot name, which tells it from a texture file name.
const SLOT_PREFIX: char = '$';

/// One property of a blender.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveShadersProperty {
  pub name: String,
  /// Type of the property, named as in `xrEngine/Properties.h`.
  pub kind: String,
  /// Value as text, empty for a marker, which has none.
  pub value: String,
  /// Texture file of a texture property, absent when it names a slot the renderer fills.
  pub texture: Option<ArchiveReference>,
}

impl ArchiveShadersProperty {
  /// Describes every property of one blender and resolves the textures among them.
  pub fn of_all(source: &ArchiveDescribeSource<'_>, properties: &[ShaderBlenderProperty]) -> Vec<Self> {
    properties
      .iter()
      .map(|property| Self {
        name: property.name.clone(),
        kind: Self::get_kind_label(property.value.kind()).to_owned(),
        value: Self::format_value(&property.value),
        texture: Self::find_texture(source, &property.value),
      })
      .collect()
  }

  /// Returns the engine's name of a property type.
  const fn get_kind_label(kind: ShaderBlenderPropertyKind) -> &'static str {
    match kind {
      ShaderBlenderPropertyKind::Marker => "Marker",
      ShaderBlenderPropertyKind::Matrix => "Matrix",
      ShaderBlenderPropertyKind::Constant => "Constant",
      ShaderBlenderPropertyKind::Texture => "Texture",
      ShaderBlenderPropertyKind::Integer => "Integer",
      ShaderBlenderPropertyKind::Float => "Float",
      ShaderBlenderPropertyKind::Bool => "Bool",
      ShaderBlenderPropertyKind::Token => "Token",
      ShaderBlenderPropertyKind::ClassId => "Class id",
      ShaderBlenderPropertyKind::Object => "Object",
      ShaderBlenderPropertyKind::Text => "Text",
    }
  }

  /// Formats a property's value as one line of text.
  ///
  /// A number keeps the range the editor clamps it to, which shows whether the value is at an end of it.
  fn format_value(value: &ShaderBlenderPropertyValue) -> String {
    match value {
      ShaderBlenderPropertyValue::Marker => String::new(),
      ShaderBlenderPropertyValue::Matrix(text)
      | ShaderBlenderPropertyValue::Constant(text)
      | ShaderBlenderPropertyValue::Texture(text)
      | ShaderBlenderPropertyValue::Object(text)
      | ShaderBlenderPropertyValue::Text(text) => text.clone(),
      ShaderBlenderPropertyValue::Integer {
        value,
        minimum,
        maximum,
      } => format!("{value} ({minimum} to {maximum})"),
      ShaderBlenderPropertyValue::Float {
        value,
        minimum,
        maximum,
      } => format!("{value} ({minimum} to {maximum})"),
      ShaderBlenderPropertyValue::Bool(value) => String::from(if *value { "true" } else { "false" }),
      ShaderBlenderPropertyValue::Token { selected, items } => Self::format_token_value(*selected, items),
      ShaderBlenderPropertyValue::ClassId { selected, items } => {
        format!("{selected} of {} classes", items.len())
      }
    }
  }

  /// Returns the label of the selected token, or its number when the list has no such token.
  fn format_token_value(selected: u32, items: &[ShaderBlenderToken]) -> String {
    items
      .iter()
      .find(|token| token.id == selected)
      .map_or_else(|| selected.to_string(), |token| token.label.clone())
  }

  /// Returns the texture file a property names, or `None` for another property type, an empty name or an engine slot.
  fn find_texture(source: &ArchiveDescribeSource<'_>, value: &ShaderBlenderPropertyValue) -> Option<ArchiveReference> {
    let name: &String = match value {
      ShaderBlenderPropertyValue::Texture(name) => name,
      _ => return None,
    };

    if name.is_empty() || name.starts_with(SLOT_PREFIX) {
      return None;
    }

    Some(ArchiveReference::resolve(source, XrayAssetType::Dds, name))
  }
}

#[cfg(test)]
mod tests {
  use xray_shaders::{ShaderBlenderPropertyValue, ShaderBlenderToken};

  use super::ArchiveShadersProperty;

  #[test]
  fn a_bounded_number_keeps_the_range_the_editor_clamps_it_to() {
    assert_eq!(
      ArchiveShadersProperty::format_value(&ShaderBlenderPropertyValue::Integer {
        value: 4,
        minimum: 0,
        maximum: 8,
      }),
      "4 (0 to 8)"
    );
  }

  #[test]
  fn a_token_reads_as_the_label_it_selected() {
    let value: ShaderBlenderPropertyValue = ShaderBlenderPropertyValue::Token {
      selected: 2,
      items: vec![
        ShaderBlenderToken {
          id: 1,
          label: String::from("Opaque"),
        },
        ShaderBlenderToken {
          id: 2,
          label: String::from("Blend"),
        },
      ],
    };

    assert_eq!(ArchiveShadersProperty::format_value(&value), "Blend");
  }

  #[test]
  fn a_selection_no_token_carries_reads_as_the_number_it_is() {
    let value: ShaderBlenderPropertyValue = ShaderBlenderPropertyValue::Token {
      selected: 9,
      items: Vec::new(),
    };

    assert_eq!(ArchiveShadersProperty::format_value(&value), "9");
  }

  #[test]
  fn a_marker_carries_no_value_at_all() {
    assert_eq!(
      ArchiveShadersProperty::format_value(&ShaderBlenderPropertyValue::Marker),
      ""
    );
  }
}
