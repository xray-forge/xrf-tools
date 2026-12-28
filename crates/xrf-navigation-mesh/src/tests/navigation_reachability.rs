use crate::tests::fixtures::{FloorPlan, MeshProbe};
use crate::{NavigationMesh, NavigationReachability};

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

/// Returns whether a creature gets to each of the three floors.
fn get_reached(plan: &FloorPlan) -> [bool; 3] {
  let (heightfield, mesh) = plan.build();
  let reached: NavigationReachability = NavigationReachability::of_main_island(&mesh);
  let probe: MeshProbe<'_> = MeshProbe {
    heightfield: &heightfield,
    mesh: &mesh,
  };

  [1, 10, 18].map(|cell| reached.is_reachable(probe.find_polygon(cell).expect("ground")))
}

#[test]
fn a_creature_gets_down_a_drop_and_never_up_one() {
  let mut plan: FloorPlan = create_steps([3.0, 0.0, -3.0]);

  plan.add_link((3, 4), (4, 4));
  plan.add_link((15, 4), (16, 4));

  assert_eq!(get_reached(&plan), [false, true, true]);
}

#[test]
fn a_connection_leads_nowhere_on_foot() {
  let mut plan: FloorPlan = create_steps([8.0, 0.0, 0.0]);

  plan.add_link((3, 4), (4, 4));
  plan.add_link((4, 4), (3, 4));

  assert_eq!(get_reached(&plan), [false, true, true]);
}

#[test]
fn nothing_is_reachable_on_an_empty_mesh() {
  let mesh: NavigationMesh = FloorPlan::new(4, 4, |_, _| None).build().1;

  assert_eq!(mesh.get_polygon_count(), 0);
  NavigationReachability::of_main_island(&mesh);
}
