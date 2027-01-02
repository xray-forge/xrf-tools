use xray_level::{
  DetailModel, DetailVertex, LevelCformFace, LevelCformGeometry, LevelDetailsFile, LevelDetailsHeader, LevelDetailsSlot,
};
use xrf_error::XrfResult;
use xrf_math::Vector3d;
use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{RenderGrassLayer, RenderGrassLight, RenderGrassModel, RenderGrassSlot, RenderSceneGrass};

use crate::XrayGrassImport;

const PASSABLE: u16 = 9;

fn planted(base: f32) -> [u32; LevelDetailsSlot::WORDS] {
  let packed_base: u64 = ((base + 200.0) / 0.2).round() as u64;
  let word: u64 = packed_base | (20 << 12) | (0x3F << 26) | (0x3F << 32) | (0x3F << 38) | (5 << 44) | (7 << 48);

  [word as u32, (word >> 32) as u32, 0x4321, 0]
}

fn empty() -> [u32; LevelDetailsSlot::WORDS] {
  let word: u64 = (0x3F << 20) | (0x3F << 26) | (0x3F << 32) | (0x3F << 38);

  [word as u32, (word >> 32) as u32, 0, 0]
}

/// World slots -1 to 1 along `x`, planted, empty, and planted over no ground, then an empty row.
fn details() -> LevelDetailsFile {
  LevelDetailsFile {
    header: LevelDetailsHeader {
      version: 3,
      object_count: 1,
      offset_x: 1,
      offset_z: 0,
      size_x: 3,
      size_z: 2,
    },
    objects: vec![DetailModel {
      shader: String::from("details\\blend"),
      texture: String::from("detail\\grass"),
      flags: 0,
      min_scale: 0.5,
      max_scale: 1.5,
      vertices: vec![
        DetailVertex {
          position: Vector3d::new(-1.0, 0.0, 1.0),
          u: 0.0,
          v: 1.0,
        },
        DetailVertex {
          position: Vector3d::new(1.0, 0.0, 1.0),
          u: 1.0,
          v: 1.0,
        },
        DetailVertex {
          position: Vector3d::new(0.0, 2.0, -1.0),
          u: 0.5,
          v: 0.0,
        },
      ],
      indices: vec![0, 1, 2],
    }],
    slots: vec![planted(0.0), empty(), planted(50.0), empty(), empty(), empty()],
  }
}

fn face(vertices: [u32; 3], material: u16) -> LevelCformFace {
  LevelCformFace {
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    material,
    sector: 0,
    vertices,
  }
}

fn ground() -> Vec<Vector3d> {
  vec![
    Vector3d::new(-2.0, 1.0, -1.0),
    Vector3d::new(-2.0, 1.0, 1.0),
    Vector3d::new(2.0, 1.0, 1.0),
  ]
}

fn import(cutoffs: &[f32]) -> RenderSceneGrass {
  let details: LevelDetailsFile = details();
  let collision: LevelCformGeometry =
    LevelCformGeometry::new(ground(), vec![face([0, 1, 2], PASSABLE), face([0, 1, 2], 1)]).expect("a valid form");

  XrayGrassImport::new(&details, cutoffs, &collision, &|material: u16| material == PASSABLE).import()
}

#[test]
fn plants_a_slot_over_solid_ground_alone() {
  let grass: RenderSceneGrass = import(&[]);

  // The rows turn with `z`, so the planted one is the last before the world's origin.
  assert_eq!((grass.size_x, grass.size_z), (3, 2));
  assert_eq!((grass.offset_x, grass.offset_z), (1, 2));
  // The row's third cell plants too, but stands over no ground.
  assert_eq!(grass.cells, [0, 0, 0, 1, 0, 0]);
  assert_eq!(grass.slot_triangles, [0]);
  assert_eq!(grass.triangles.len(), 1);
  assert_eq!(
    grass.slots,
    [RenderGrassSlot::new(
      0.0,
      2.0,
      [
        Some(RenderGrassLayer {
          model: 0,
          densities: [3, 4, 1, 2],
        }),
        None,
        None,
        None,
      ],
      RenderGrassLight {
        sun: 5,
        sky_visibility: 7,
        ..RenderGrassLight::default()
      },
      0..1,
    )]
  );
}

#[test]
fn keeps_the_ground_facing_up_in_the_renderers_space() {
  let [first, second, third]: [Vec3; 3] = import(&[]).triangles[0];

  // Each `z` is negated and the last two corners swapped.
  assert_eq!(
    [first, second, third],
    [
      Vec3::new(-2.0, 1.0, 1.0),
      Vec3::new(2.0, 1.0, -1.0),
      Vec3::new(-2.0, 1.0, -1.0),
    ]
  );
  // The planting's ray straight down takes a positive determinant as a face turned to it.
  assert!((second - first).dot(Vec3::NEG_Y.cross(third - first)) > 0.0);
}

#[test]
fn imports_a_model_at_the_scales_it_is_planted_at() {
  let grass: RenderSceneGrass = import(&[0.25]);
  let model: &RenderGrassModel = &grass.models[0];

  assert_eq!(model.texture, "detail\\grass");
  assert!(model.is_waving);
  assert_eq!(model.cutoff, 0.25);
  // Half of the least, and 0.9 of the most.
  assert_eq!((model.min_scale, model.max_scale), (0.25, 1.5 * 0.9));
  assert_eq!(model.indices, [0, 2, 1]);
  assert_eq!(model.vertices[0].position, Vec3::new(-1.0, 0.0, -1.0));
  assert_eq!(model.vertices[2].uv, Vec2::new(0.5, 0.0));
  assert_eq!(import(&[]).models[0].cutoff, 0.0);
}

#[test]
fn takes_a_triangle_reaching_far_past_the_grid_and_skips_one_standing_nowhere() -> XrfResult {
  let details: LevelDetailsFile = details();
  // One triangle reaches the limit of `f32`, and another has a corner that is not a number.
  let collision: LevelCformGeometry = LevelCformGeometry::new(
    vec![
      Vector3d::new(-2.0, 1.0, -1.0),
      Vector3d::new(f32::MAX, 1.0, 1.0),
      Vector3d::new(-2.0, 1.0, 1.0),
      Vector3d::new(f32::NAN, 1.0, 1.0),
    ],
    vec![face([0, 1, 2], 1), face([0, 3, 2], 1)],
  )?;
  let grass: RenderSceneGrass = XrayGrassImport::new(&details, &[], &collision, &|_: u16| false).import();

  // The wide triangle lies under the first cell; the other one is under none.
  assert_eq!(grass.slots.len(), 1);
  assert_eq!(grass.slot_triangles, [0]);

  Ok(())
}
