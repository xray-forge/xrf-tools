use xrf_collections::HashMap;
use xrf_ltx::Ltx;

use crate::equipment::{EquipmentGridOverlap, EquipmentGridRect, InventorySpriteDescriptor};

/// Finds inventory icon rectangles that overlap without being identical.
///
/// Identical rectangles are not reported. Sharing a slot is legitimate and expected for `_nimble`,
/// `_snag` and the `pri_a15_` quest copies.
pub struct EquipmentGridVerifier {}

impl EquipmentGridVerifier {
  /// Every two sections whose rectangles overlap, by the top left cell they share, then by name.
  pub fn find_overlaps(ltx: &Ltx) -> Vec<EquipmentGridOverlap> {
    let descriptors: Vec<InventorySpriteDescriptor> = InventorySpriteDescriptor::new_list_from_ltx(ltx);
    let mut sharing: HashMap<EquipmentGridRect, Vec<&str>> = HashMap::new();

    for descriptor in &descriptors {
      sharing
        .entry(descriptor.get_grid_rect())
        .or_default()
        .push(&descriptor.section);
    }

    let mut slots: Vec<(EquipmentGridRect, Vec<&str>)> = sharing.into_iter().collect();
    let mut overlaps: Vec<EquipmentGridOverlap> = Vec::new();

    slots.sort_unstable_by_key(|(rect, _)| rect.y);

    for (index, (rect, sections)) in slots.iter().enumerate() {
      // Sorted by row, so the first slot starting below this one ends those that can reach it.
      let reaching = slots[index + 1..]
        .iter()
        .take_while(|(other, _)| other.y < rect.get_bottom());

      for (other, other_sections) in reaching {
        let Some(shared) = rect.intersect(other) else {
          continue;
        };

        for section in sections {
          for other_section in other_sections {
            overlaps.push(EquipmentGridOverlap {
              first: String::from(*section.min(other_section)),
              second: String::from(*section.max(other_section)),
              cell: (shared.x, shared.y),
              overlapping_cells: shared.w.saturating_mul(shared.h),
            });
          }
        }
      }
    }

    overlaps.sort_unstable_by(|a, b| {
      (a.cell.1, a.cell.0, &a.first, &a.second).cmp(&(b.cell.1, b.cell.0, &b.first, &b.second))
    });

    overlaps
  }
}

#[cfg(test)]
mod tests {
  use xrf_ltx::{Ltx, LtxSectionWrite};

  use super::EquipmentGridVerifier;

  fn ltx_of(entries: &[(&str, u32, u32, u32, u32)]) -> Ltx {
    let mut ltx: Ltx = Ltx::new();

    for (name, x, y, w, h) in entries {
      let mut section = ltx.with_section(*name);

      section
        .set("$inventory_icon", "true")
        .set("inv_grid_x", x)
        .set("inv_grid_y", y)
        .set("inv_grid_width", w)
        .set("inv_grid_height", h);
    }

    ltx
  }

  #[test]
  fn reports_a_rect_reaching_into_a_neighbour() {
    // The real case this exists for: a 4 wide rect spanning a 2 wide one beside it.
    let ltx: Ltx = ltx_of(&[("wpn_rpg7_missile", 15, 5, 4, 1), ("wpn_colt1911", 16, 5, 2, 1)]);
    let overlaps = EquipmentGridVerifier::find_overlaps(&ltx);

    assert_eq!(overlaps.len(), 1);
    assert_eq!(overlaps[0].first, "wpn_colt1911");
    assert_eq!(overlaps[0].second, "wpn_rpg7_missile");
    assert_eq!(overlaps[0].cell, (16, 5));
    assert_eq!(overlaps[0].overlapping_cells, 2);
  }

  #[test]
  fn ignores_identical_rects_because_variants_share_slots_by_design() {
    let ltx: Ltx = ltx_of(&[("wpn_pm", 18, 0, 2, 1), ("wpn_pm_actor", 18, 0, 2, 1)]);

    assert!(EquipmentGridVerifier::find_overlaps(&ltx).is_empty());
  }

  #[test]
  fn ignores_rects_that_only_touch() {
    let ltx: Ltx = ltx_of(&[("wpn_pm", 18, 0, 2, 1), ("wpn_fort", 20, 0, 1, 1)]);

    assert!(EquipmentGridVerifier::find_overlaps(&ltx).is_empty());
  }

  #[test]
  fn detects_vertical_overlap() {
    let ltx: Ltx = ltx_of(&[("wpn_svd", 20, 0, 6, 2), ("wpn_something", 21, 1, 2, 1)]);
    let overlaps = EquipmentGridVerifier::find_overlaps(&ltx);

    assert_eq!(overlaps.len(), 1);
    assert_eq!(overlaps[0].cell, (21, 1));
    assert_eq!(overlaps[0].overlapping_cells, 2);
  }

  #[test]
  fn lists_every_variant_a_neighbour_reaches_by_name() {
    let ltx: Ltx = ltx_of(&[
      ("wpn_b_nimble", 2, 0, 2, 1),
      ("wpn_b", 2, 0, 2, 1),
      ("wpn_a", 0, 0, 3, 1),
      ("wpn_b_snag", 2, 0, 2, 1),
    ]);
    let names: Vec<(String, String)> = EquipmentGridVerifier::find_overlaps(&ltx)
      .into_iter()
      .map(|overlap| (overlap.first, overlap.second))
      .collect();

    assert_eq!(
      names,
      ["wpn_b", "wpn_b_nimble", "wpn_b_snag"].map(|variant| (String::from("wpn_a"), String::from(variant)))
    );
  }

  #[test]
  fn answers_for_rects_no_sheet_could_hold() {
    let ltx: Ltx = ltx_of(&[
      ("wpn_wide", 0, 0, u32::MAX, u32::MAX),
      ("wpn_far", u32::MAX, u32::MAX, 1, 1),
      ("wpn_near", 3, 2, 2, 1),
    ]);
    let overlaps = EquipmentGridVerifier::find_overlaps(&ltx);

    assert_eq!(overlaps.len(), 1);
    assert_eq!((overlaps[0].cell, overlaps[0].overlapping_cells), ((3, 2), 2));
  }
}
