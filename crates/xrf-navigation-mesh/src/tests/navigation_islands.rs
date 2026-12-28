use crate::fixtures::FloorPlan;
use crate::tests::fixtures::MeshProbe;
use crate::{NavigationMesh, NavigationPolygonId};

/// Three floors side by side, of 4, 12 and 4 columns, `heights` metres high.
fn create_steps([first, main, last]: [f32; 3]) -> FloorPlan {
  FloorPlan::new(20, 8, move |column, _| {
    Some(match column {
      0..4 => first,
      4..16 => main,
      _ => last,
    })
  })
}

/// Returns for each of the three floors whether a creature gets from it to each of them.
fn get_reached(plan: &FloorPlan) -> [[bool; 3]; 3] {
  let (heightfield, mesh) = plan.build();
  let probe: MeshProbe<'_> = MeshProbe {
    heightfield: &heightfield,
    mesh: &mesh,
  };
  let floors: [NavigationPolygonId; 3] = [1, 10, 18].map(|cell| probe.find_polygon(cell).expect("ground"));

  // The middle floor is the largest.
  assert_eq!(
    floors.map(|to| mesh.is_reachable_from_main_island(to)),
    floors.map(|to| mesh.is_reachable(floors[1], to))
  );

  floors.map(|from| floors.map(|to| mesh.is_reachable(from, to)))
}

#[test]
fn a_creature_gets_down_drops_over_several_islands_and_never_back_up() {
  let mut plan: FloorPlan = create_steps([3.0, 0.0, -3.0]);

  plan.add_link((3, 4), (4, 4));
  plan.add_link((15, 4), (16, 4));

  assert_eq!(plan.build().1.get_island_count(), 3);
  assert_eq!(
    get_reached(&plan),
    [[true, true, true], [false, true, true], [false, false, true]]
  );
}

#[test]
fn a_connection_leads_nowhere_on_foot() {
  let mut plan: FloorPlan = create_steps([8.0, 0.0, 0.0]);

  plan.add_link((3, 4), (4, 4));
  plan.add_link((4, 4), (3, 4));

  assert_eq!(plan.build().1.get_island_count(), 2);
  assert_eq!(
    get_reached(&plan),
    [[true, false, false], [false, true, true], [false, true, true]]
  );
}

#[test]
fn an_empty_mesh_has_no_island() {
  let mesh: NavigationMesh = FloorPlan::new(4, 4, |_, _| None).build().1;

  assert_eq!(mesh.get_island_count(), 0);
}
