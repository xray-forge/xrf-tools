use xrf_math::glam::Vec3;

use crate::fixtures::FloorPlan;
use crate::tests::fixtures::MeshProbe;
use crate::{NavigationLink, NavigationLinkKind, NavigationMesh};

/// Two floors side by side, the one from column 6 on `rise` metres over the other.
fn create_ledge(rise: f32) -> FloorPlan {
  FloorPlan::new(12, 12, |column, _| Some(if column < 6 { 0.0 } else { rise }))
}

fn get_links(mesh: &NavigationMesh) -> Vec<NavigationLink> {
  mesh
    .get_polygon_ids()
    .flat_map(|id| mesh.get_polygon(id).get_links().to_vec())
    .collect()
}

#[test]
fn a_ledge_is_a_drop_one_way() {
  let mut plan: FloorPlan = create_ledge(3.0);

  plan.add_link((6, 4), (5, 4));

  let (heightfield, mesh) = plan.build();
  let links: Vec<NavigationLink> = get_links(&mesh);
  let probe: MeshProbe<'_> = MeshProbe {
    heightfield: &heightfield,
    mesh: &mesh,
  };

  assert_eq!(links.len(), 1);
  assert_eq!(links[0].kind, NavigationLinkKind::Drop);
  assert_eq!((links[0].start.y, links[0].end.y), (3.0, 0.0));
  assert_eq!(
    mesh.find_nearest_polygon(links[0].end, 0.0, 0.5),
    Some(links[0].polygon)
  );
  assert_eq!(probe.mesh.get_island_count(), 2);
  assert_eq!(probe.get_wrong_steps(), []);
}

#[test]
fn a_high_way_both_ways_is_a_connection_from_each_end() {
  let mut plan: FloorPlan = create_ledge(30.0);

  plan.add_link((6, 4), (5, 4));
  plan.add_link((5, 4), (6, 4));

  let (heightfield, mesh) = plan.build();
  let links: Vec<NavigationLink> = get_links(&mesh);
  let ends: Vec<(Vec3, Vec3)> = links.iter().map(|link| (link.start, link.end)).collect();
  let probe: MeshProbe<'_> = MeshProbe {
    heightfield: &heightfield,
    mesh: &mesh,
  };

  assert!(links.iter().all(|link| link.kind == NavigationLinkKind::Connection));
  assert_eq!(links.len(), 2);
  assert_eq!(ends[0], (ends[1].1, ends[1].0));
  assert_eq!(probe.mesh.get_island_count(), 2);
}

#[test]
fn a_way_up_or_far_down_is_no_drop() {
  for (from, to) in [((5, 4), (6, 4)), ((6, 4), (5, 4))] {
    let mut plan: FloorPlan = create_ledge(5.0);

    plan.add_link(from, to);

    let links: Vec<NavigationLink> = get_links(&plan.build().1);

    assert_eq!(links.len(), 1);
    assert_eq!(links[0].kind, NavigationLinkKind::Connection);
  }
}

#[test]
fn a_link_joins_two_tiles() {
  let mut plan: FloorPlan = FloorPlan::new(64, 12, |column, _| Some(if column < 32 { 0.0 } else { 3.0 }));

  plan.add_link((32, 4), (31, 4));

  let mesh: NavigationMesh = plan.build().1;
  let links: Vec<NavigationLink> = get_links(&mesh);

  assert_eq!(links.len(), 1);
  assert_eq!(
    mesh.find_nearest_polygon(links[0].end, 0.0, 0.5),
    Some(links[0].polygon)
  );
}

#[test]
fn a_lone_cell_keeps_its_links() {
  let mut plan: FloorPlan = FloorPlan::new(12, 12, |column, row| {
    Some(if (column, row) == (5, 5) { 20.0 } else { 0.0 })
  });

  plan.add_link((5, 5), (6, 5));
  plan.add_link((6, 5), (5, 5));

  let (heightfield, mesh) = plan.build();
  let probe: MeshProbe<'_> = MeshProbe {
    heightfield: &heightfield,
    mesh: &mesh,
  };

  assert_eq!(get_links(&mesh).len(), 2);
  assert_eq!(probe.get_uncovered(), []);
  assert_eq!(probe.get_wrong_steps(), []);
}

#[test]
fn plain_ground_has_no_links() {
  assert!(get_links(&create_ledge(1.0).build().1).is_empty());
}
