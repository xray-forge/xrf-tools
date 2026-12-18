use xrf_item::{Item, ItemPlaceChange};
use xrf_ltx::Ltx;
use xrf_math::Rect;

use crate::composition::tests::fixtures::{read_items, read_ltx};
use crate::composition::{EquipmentSheetSlot, EquipmentSlotEdits, SlotChoice};

/// What the one slot of `sections` chooses: the item shown and those unlike it, where only items with no
/// `inv_icon_render` may be drawn.
fn choose(sections: &[(&str, &str, u32, &str)]) -> Result<(String, Vec<String>), &'static str> {
  choose_edited(sections, &EquipmentSlotEdits::default())
}

/// As [`choose`], with `edits` laying the items and picking among them.
fn choose_edited(
  sections: &[(&str, &str, u32, &str)],
  edits: &EquipmentSlotEdits,
) -> Result<(String, Vec<String>), &'static str> {
  let ltx: Ltx = read_ltx(sections);
  let items: Vec<Item> = read_items(&ltx);
  let slots: Vec<EquipmentSheetSlot<'_>> = EquipmentSheetSlot::list(&ltx, &items, edits);
  let [slot] = slots.as_slice() else {
    panic!("one slot, not {}", slots.len());
  };
  let choice: SlotChoice<'_> = slot.choose(&|item| {
    ltx
      .section(&item.section)
      .filter(|section| section.get("inv_icon_render").is_none())
      .and(item.visual.clone())
  });

  match choice {
    SlotChoice::Item { item, unlike, .. } => Ok((
      item.section.clone(),
      unlike.iter().map(|item| item.section.clone()).collect(),
    )),
    SlotChoice::Disputed => Err("disputed"),
    SlotChoice::Unpictured => Err("unpictured"),
  }
}

#[test]
fn shows_the_model_most_of_its_items_have_whichever_is_declared_first() {
  assert_eq!(
    choose(&[
      ("quest_rifle", "II_ATTCH", 0, "visual = another"),
      ("rifle", "WP_AK74", 0, "visual = rifle"),
      ("rifle_tuned", "WP_AK74", 0, "visual = rifle"),
    ]),
    Ok((String::from("rifle"), vec![String::from("quest_rifle")]))
  );
}

#[test]
fn shows_one_of_the_commonest_category_of_those_sharing_a_model() {
  assert_eq!(
    choose(&[
      ("quest_rifle", "II_ATTCH", 0, "visual = rifle"),
      ("rifle", "WP_AK74", 0, "visual = rifle"),
      ("rifle_tuned", "WP_AK74", 0, "visual = rifle"),
    ]),
    Ok((String::from("rifle"), Vec::new()))
  );
}

#[test]
fn keeps_a_slot_whose_items_have_no_model_in_common_unless_the_others_are_not_drawn() {
  let bolt: (&str, &str, u32, &str) = ("bolt", "II_BOLT", 0, "");

  assert_eq!(choose(&[("barrel", "II_EXPLO", 0, ""), bolt]), Err("disputed"));
  assert_eq!(
    choose(&[("barrel", "II_EXPLO", 0, "inv_icon_render = none"), bolt]),
    Ok((String::from("bolt"), Vec::new()))
  );
  assert_eq!(
    choose(&[("barrel", "II_EXPLO", 0, "inv_icon_render = none")]),
    Err("unpictured")
  );
}

#[test]
fn takes_a_file_of_its_own_whatever_may_be_drawn() {
  assert_eq!(
    choose(&[("medkit", "II_MEDKI", 0, "inv_icon = ui\\medkit\ninv_icon_render = none")]),
    Ok((String::from("medkit"), Vec::new()))
  );
}

#[test]
fn shows_the_item_picked_whatever_the_others_look_like() {
  let picked = |section: &str| EquipmentSlotEdits {
    picks: vec![String::from(section)],
    ..EquipmentSlotEdits::default()
  };
  let disputed: [(&str, &str, u32, &str); 2] = [("barrel", "II_EXPLO", 0, ""), ("bolt", "II_BOLT", 0, "")];

  assert_eq!(
    choose_edited(&disputed, &picked("bolt")),
    Ok((String::from("bolt"), vec![String::from("barrel")]))
  );
  assert_eq!(choose_edited(&disputed, &picked("vodka")), Err("disputed"));

  let both: EquipmentSlotEdits = EquipmentSlotEdits {
    picks: vec![String::from("bolt"), String::from("barrel")],
    ..EquipmentSlotEdits::default()
  };

  assert_eq!(
    choose_edited(&disputed, &both),
    Ok((String::from("barrel"), vec![String::from("bolt")]))
  );
}

#[test]
fn lays_an_item_where_it_is_placed_and_its_pick_goes_with_it() {
  let ltx: Ltx = read_ltx(&[
    ("barrel", "II_EXPLO", 0, ""),
    ("bolt", "II_BOLT", 0, ""),
    ("bread", "II_FOOD", 0, ""),
  ]);
  let items: Vec<Item> = read_items(&ltx);
  let edits: EquipmentSlotEdits = EquipmentSlotEdits {
    places: vec![ItemPlaceChange {
      section: String::from("bolt"),
      read: Rect::new(0, 0, 1, 1),
      place: Rect::new(2, 0, 1, 1),
    }],
    picks: vec![String::from("bolt")],
    size: None,
  };
  let slots: Vec<EquipmentSheetSlot<'_>> = EquipmentSheetSlot::list(&ltx, &items, &edits);
  let [left, own] = slots.as_slice() else {
    panic!("two slots, not {}", slots.len());
  };

  assert_eq!(
    left.list_sections(),
    vec![String::from("barrel"), String::from("bread")]
  );
  assert!(left.picked.is_none());
  assert_eq!((own.cells, own.read), (Rect::new(2, 0, 1, 1), Rect::new(0, 0, 1, 1)));
  assert_eq!(own.list_sections(), vec![String::from("bolt")]);
  // Alone in its slot, there is nothing to pick it among.
  assert!(own.picked.is_none());
}
