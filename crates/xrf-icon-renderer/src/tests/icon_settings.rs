use xrf_item::ItemCells;
use xrf_math::{Sphere, Vector3d};
use xrf_renderer_contract::{RenderObjectCapture, RenderObjectLook};
use xrf_setting_schema::SettingSchema;

use crate::settings::{IconPreset, IconPresetEntry, IconSettings, IconView, IconViewEntry};

#[test]
fn asks_for_as_many_pixels_as_its_cells_hold() {
  let settings: IconSettings = IconSettings {
    view: IconView::default(),
    look: IconPreset::default().get_look(),
    density: 100,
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
}

#[test]
fn every_view_and_look_stands_within_its_own_bounds() {
  for IconViewEntry { category, view } in IconViewEntry::list_all() {
    let mut held: IconView = view;

    held.hold_to_bounds();

    assert_eq!(held, view, "{category:?}");
  }

  for IconPresetEntry { label, look, .. } in IconPresetEntry::list_all() {
    let mut held: RenderObjectLook = look;

    held.hold_to_bounds();

    assert_eq!(held, look, "{label}");
  }
}
