use xrf_item::{ITEM_CATEGORIES, ItemCategory, ItemCells};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_renderer_contract::{RenderObjectCapture, RenderObjectLook, RenderTextureFiltering};
use xrf_setting_schema::SettingSchema;

use crate::settings::{IconPreset, IconPresetEntry, IconQuality, IconSettings, IconView, ModelRest};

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
  for (entry, rest) in ITEM_CATEGORIES
    .iter()
    .flat_map(|entry| [(entry, ModelRest::Lying), (entry, ModelRest::Standing)])
  {
    let view: IconView = IconView::of_category(entry.category, || rest);
    let mut held: IconView = view;

    held.hold_to_bounds();

    assert_eq!(held, view, "{:?} {rest:?}", entry.category);
  }

  for IconPresetEntry { label, look, .. } in IconPresetEntry::list_all() {
    let mut held: RenderObjectLook = look;

    held.hold_to_bounds();

    assert_eq!(held, look, "{label}");
  }
}

#[test]
fn what_is_worn_is_seen_from_its_front_however_its_model_rests() {
  let view_of = |category: ItemCategory, [x, y, z]: [f32; 3]| -> IconView {
    IconView::of_category(category, || {
      ModelRest::of_bounds(&Aabb {
        min: Vector3d::new(-x / 2.0, 0.0, -z / 2.0),
        max: Vector3d::new(x / 2.0, y, z / 2.0),
      })
    })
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
fn only_what_is_worn_asks_how_its_model_rests() {
  IconView::of_category(ItemCategory::Rifles, || panic!("a rifle's view needs no model"));
}
