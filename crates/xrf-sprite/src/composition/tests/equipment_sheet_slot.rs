use xrf_item::Item;
use xrf_ltx::Ltx;

use crate::composition::tests::fixtures::{read_items, read_ltx};
use crate::composition::{EquipmentSheetSlot, SlotChoice};

/// What the one slot of `sections` chooses: the item shown and those unlike it, where only items with no
/// `inv_icon_render` may be drawn.
fn choose(sections: &[(&str, &str, u32, &str)]) -> Result<(String, Vec<String>), &'static str> {
  let ltx: Ltx = read_ltx(sections);
  let items: Vec<Item> = read_items(&ltx);
  let slots: Vec<EquipmentSheetSlot<'_>> = EquipmentSheetSlot::list(&ltx, &items);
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
    SlotChoice::Item { item, unlike } => Ok((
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
