use xrf_error::XrfResult;
use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{CameraView, EngineSpace, RenderMapCapture};
use xrf_renderer_scene::{StaticDepthRange, SunAim, SunCascade, SunLevelExtent, SunViewRays};

use crate::capture::map::map_tile::MapTile;
use crate::capture::map::map_tile_plan::MapTilePlan;

fn is_inside(cascade: &SunCascade, point: Vec3) -> bool {
  cascade
    .view
    .get_planes()
    .iter()
    .all(|plane: &Vec4| plane.truncate().dot(point) + plane.w >= -1e-4)
}

#[test]
fn a_sun_cascade_holds_a_map_tile_whole_in_its_diagonal() -> XrfResult {
  let plan: MapTilePlan = MapTilePlan::new(
    RenderMapCapture {
      min_x: -600.0,
      min_z: -615.0,
      max_x: 600.0,
      max_z: 585.0,
      bottom: -20.0,
      top: 80.0,
      width: 1024,
      height: 1024,
      supersampling: 1,
      settle_frames: 1,
      is_grassed: false,
    },
    8192,
  )?;
  let tile: &MapTile = &plan.tiles[0];
  let camera: CameraView = tile.get_view();

  for light in [
    Vec3::NEG_Y,
    Vec3::new(0.3, -0.2, -0.9).normalize(),
    Vec3::new(-0.7, -0.3, 0.6).normalize(),
  ] {
    let mut rays: SunViewRays = SunViewRays::new(&camera);
    let mut cascade: SunCascade = SunCascade::default();

    cascade.fit(
      &camera,
      &mut rays,
      SunAim::at(light),
      camera.get_orthographic_extent().map_or(0.0, |extent| extent.length()),
      4096,
      SunLevelExtent {
        along: StaticDepthRange {
          nearest: -2000.0,
          farthest: 2000.0,
        },
        up: StaticDepthRange {
          nearest: 0.0,
          farthest: f32::INFINITY,
        },
      },
    );

    for x in [tile.min_x, tile.max_x] {
      for y in [tile.bottom, tile.top] {
        for z in [tile.min_z, tile.max_z] {
          let corner: Vec3 = EngineSpace::mirror(Vec3::new(x, y, z));

          assert!(is_inside(&cascade, corner), "{light} {corner}");
        }
      }
    }
  }

  Ok(())
}
