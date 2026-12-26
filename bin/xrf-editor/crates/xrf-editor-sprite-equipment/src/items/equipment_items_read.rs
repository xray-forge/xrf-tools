use serde::Serialize;
use xrf_error::XrfResult;
use xrf_icon_renderer::{ItemIconSettings, ItemTree};

use crate::items::EquipmentItemFailure;

/// Icon settings of the requested items; an item with broken configs fails alone.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItemsRead {
  pub items: Vec<ItemIconSettings>,
  pub failures: Vec<EquipmentItemFailure>,
}

impl EquipmentItemsRead {
  /// Reads the items `sections`, or fails each with the tree's error when `tree` could not be read.
  pub fn read_or_fail(tree: &XrfResult<ItemTree>, sections: &[String]) -> Self {
    match tree {
      Ok(tree) => Self::read(tree, sections),
      Err(error) => Self {
        items: Vec::new(),
        failures: sections
          .iter()
          .map(|section| EquipmentItemFailure {
            section: section.clone(),
            reason: error.to_string(),
          })
          .collect(),
      },
    }
  }

  /// Reads the items `sections` of `tree`.
  pub fn read(tree: &ItemTree, sections: &[String]) -> Self {
    let mut read: Self = Self {
      items: Vec::new(),
      failures: Vec::new(),
    };

    for section in sections {
      match tree.read_icon(section) {
        Ok(item) => read.items.push(item),
        Err(error) => read.failures.push(EquipmentItemFailure {
          section: section.clone(),
          reason: error.to_string(),
        }),
      }
    }

    read
  }
}
