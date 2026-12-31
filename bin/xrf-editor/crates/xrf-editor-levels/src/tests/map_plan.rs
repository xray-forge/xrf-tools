use xrf_level_map_renderer::LevelMapRequest;
use xrf_level_source::LevelMapArea;

use crate::viewer::export::map::MapPlanOutcome;

#[test]
fn keeps_the_supersampling_of_the_size_without_a_map() {
  let map: LevelMapRequest = LevelMapRequest {
    area: LevelMapArea {
      min_x: 0.0,
      min_z: 0.0,
      max_x: 10.0,
      max_z: 10.0,
    },
    bottom: 0.0,
    top: 1.0,
    long_side: 2048,
    supersampling: None,
    settle_frames: 1,
    is_grassed: false,
  };
  let planned: MapPlanOutcome = MapPlanOutcome::new(&map);
  let refused: MapPlanOutcome = MapPlanOutcome::new(&LevelMapRequest { top: -1.0, ..map });

  assert!(planned.plan.is_some());
  assert_eq!(refused, MapPlanOutcome { plan: None, ..planned });
  assert_eq!((refused.supersampling, refused.supersamplings), (2, vec![1, 2]));
}
