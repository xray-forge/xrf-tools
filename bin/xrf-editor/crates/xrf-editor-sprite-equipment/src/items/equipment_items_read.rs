use serde::Serialize;
use xrf_error::XrfResult;
use xrf_icon_renderer::{ItemIconSettings, ItemTree};

use crate::items::EquipmentItemFailure;

/// How the configs draw the items asked for, each read on its own: one whose configs are wrong fails alone.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquipmentItemsRead {
  pub items: Vec<ItemIconSettings>,
  pub failures: Vec<EquipmentItemFailure>,
}

impl EquipmentItemsRead {
  /// The items `sections` of `tree`, each failing with the reason where the tree could not be read.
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

  /// The items `sections` of `tree`.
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
