use xrf_item::{ITEM_CATEGORIES, ItemCategory, ItemCells};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_renderer_contract::{RenderObjectCapture, RenderObjectLook, RenderTextureFiltering};
use xrf_setting_schema::SettingSchema;

use crate::settings::{IconPreset, IconPresetEntry, IconQuality, IconSettings, IconView, ModelShape};

#[test]
fn asks_for_as_many_pixels_as_its_cells_hold() {
  let settings: IconSettings = IconSettings {
    view: IconView::default(),
    look: IconPreset::default().get_look(),
    quality: IconQuality {
      density: 100,
      texture_filtering: RenderTextureFiltering::Trilinear,
      ..IconQuality::default()
    },
  };
  let capture: RenderObjectCapture = settings.to_capture(
    ItemCells { columns: 5, rows: 2 },
    &Sphere {
      center: Vector3d::new(1.0, 2.0, 3.0),
      radius: 0.5,
    },
  );

  assert_eq!((capture.width, capture.height), (500, 200));
  assert_eq!((capture.center, capture.radius), ([1.0, 2.0, 3.0], 0.5));
  assert_eq!(capture.yaw, settings.view.yaw);
  assert_eq!(capture.texture_filtering, RenderTextureFiltering::Trilinear);
}

#[test]
fn is_drawn_at_its_best_unless_asked_otherwise() {
  assert_eq!(
    IconQuality::of_density(50),
    IconQuality {
      density: 50,
      texture_filtering: RenderTextureFiltering::Anisotropic16,
      texture_lod: 0,
    }
  );
  assert!(IconQuality::DENSITIES.contains(&IconQuality::default().density));
}

#[test]
fn every_view_and_look_stands_within_its_own_bounds() {
  let shapes: [[f32; 3]; 6] = [
    [0.3, 0.3, 0.3],
    [0.3, 1.0, 0.3],
    [0.08, 0.29, 1.05],
    [0.37, 0.09, 0.97],
    [1.0, 0.1, 0.2],
    [0.03, 0.28, 0.08],
  ];
  let wide: ItemCells = ItemCells { columns: 4, rows: 1 };

  for (entry, size) in ITEM_CATEGORIES
    .iter()
    .flat_map(|entry| shapes.map(|size| (entry, size)))
  {
    let view: IconView = IconView::of_item(entry.category, wide, || shape_of(size));
    let mut held: IconView = view;

    held.hold_to_bounds();

    assert_eq!(held, view, "{:?} {size:?}", entry.category);
  }

  for IconPresetEntry { label, look, .. } in IconPresetEntry::list_all() {
    let mut held: RenderObjectLook = look;

    held.hold_to_bounds();

    assert_eq!(held, look, "{label}");
  }
}

#[test]
fn what_is_worn_is_seen_from_its_front_however_its_model_rests() {
  let view_of = |category: ItemCategory, size: [f32; 3]| {
    IconView::of_item(category, ItemCells { columns: 2, rows: 2 }, || shape_of(size))
  };

  assert_eq!(view_of(ItemCategory::Helmets, [0.24, 0.24, 0.31]), IconView::FRONT);
  assert_eq!(view_of(ItemCategory::Helmets, [0.16, 0.09, 0.25]), IconView::FRONT_UP);
  assert_eq!(
    view_of(ItemCategory::OutfitsHeavy, [0.91, 0.61, 0.95]),
    IconView::FRONT_UP
  );
  assert_eq!(view_of(ItemCategory::OutfitsHeavy, [0.6, 1.8, 0.4]), IconView::FRONT);
}

#[test]
fn a_long_model_in_long_cells_is_laid_along_them_whatever_its_category() {
  let wide: ItemCells = ItemCells { columns: 5, rows: 2 };
  let view_of = |size: [f32; 3]| IconView::of_item(ItemCategory::Quest, wide, || shape_of(size));
  let gun: IconView = view_of([0.08, 0.29, 1.05]);
  let flat: IconView = view_of([0.37, 0.09, 0.97]);
  let upright: IconView = view_of([0.03, 0.28, 0.08]);

  assert_eq!(gun, IconView::WEAPON, "a quest copy of a gun is seen as the gun");
  assert!(
    flat.pitch > 45.0 && flat.roll == 0.0,
    "one lying flat is seen from above: {flat:?}"
  );
  assert!(
    upright.roll.abs() == 90.0,
    "one standing is laid on its side: {upright:?}"
  );
  assert_eq!(
    view_of([0.42, 0.40, 0.92]),
    IconView::SMALL,
    "a torch is not long enough"
  );
  assert_eq!(
    IconView::of_item(ItemCategory::Quest, ItemCells { columns: 1, rows: 1 }, || shape_of([
      0.08, 0.29, 1.05
    ])),
    IconView::SMALL,
    "square cells keep a small thing's view"
  );
}

#[test]
fn an_artefact_is_seen_from_higher_than_a_small_thing() {
  let view: IconView = IconView::of_item(ItemCategory::Artefacts, ItemCells { columns: 1, rows: 1 }, || {
    panic!("an artefact's view needs no model")
  });

  assert_eq!(view, IconView::ARTEFACT);
  assert!(view.pitch > IconView::SMALL.pitch);
}

#[test]
fn only_what_is_worn_or_long_asks_for_its_model() {
  let wide: ItemCells = ItemCells { columns: 5, rows: 2 };

  IconView::of_item(ItemCategory::Rifles, wide, || panic!("a rifle's view needs no model"));
  IconView::of_item(ItemCategory::Food, ItemCells { columns: 1, rows: 1 }, || {
    panic!("a small thing in square cells needs no model")
  });
}

/// The shape of a model `size` large, standing on the ground.
fn shape_of([x, y, z]: [f32; 3]) -> ModelShape {
  ModelShape::of_bounds(&Aabb {
    min: Vector3d::new(-x / 2.0, 0.0, -z / 2.0),
    max: Vector3d::new(x / 2.0, y, z / 2.0),
  })
}
