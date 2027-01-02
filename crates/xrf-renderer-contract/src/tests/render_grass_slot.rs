use xrf_math::glam::UVec2;

use crate::{RenderGrassLayer, RenderGrassLight, RenderGrassSlot};

#[test]
fn packs_each_layer_and_light_value_at_its_own_place() {
  let layer = |model: u8, densities: [u8; 4]| Some(RenderGrassLayer { model, densities });
  let slot: RenderGrassSlot = RenderGrassSlot::new(
    -3.0,
    1.5,
    [
      layer(7, [1, 2, 3, 4]),
      None,
      layer(0, [15, 0, 0, 15]),
      layer(62, [0, 0, 9, 0]),
    ],
    RenderGrassLight {
      sun: 1,
      sky_visibility: 2,
      red: 3,
      green: 4,
      blue: 5,
    },
    10..13,
  );

  assert_eq!((slot.base, slot.height), (-3.0, 1.5));
  assert_eq!(slot.models, 0x3e_00_ff_07);
  assert_eq!(slot.light, 0x5_4321);
  assert_eq!(slot.densities, UVec2::new(0x0000_4321, 0x0900_f00f));
  assert_eq!((slot.first_triangle, slot.triangle_count), (10, 3));
}

#[test]
fn takes_a_value_past_full_as_full() {
  let slot: RenderGrassSlot = RenderGrassSlot::new(
    0.0,
    0.0,
    [
      Some(RenderGrassLayer {
        model: 1,
        densities: [200, 0, 0, 0],
      }),
      None,
      None,
      None,
    ],
    RenderGrassLight {
      sun: 16,
      ..RenderGrassLight::default()
    },
    0..0,
  );

  assert_eq!(slot.densities.x, 0xf);
  assert_eq!(slot.light, 0xf);
}
