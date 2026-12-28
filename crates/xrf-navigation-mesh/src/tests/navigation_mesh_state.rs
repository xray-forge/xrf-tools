use xrf_hash::ContentKey;

use crate::tests::fixtures::FloorPlan;
use crate::{NavigationMesh, NavigationMeshBuilder};

/// Bytes of the revision, the corner, the tiles' size and count, and the lengths of the lists.
const HEADER: usize = 13 * 4;

/// Level with walls, a second floor, both kinds of link and more than one tile.
fn create_mesh() -> NavigationMesh {
  let mut plan: FloorPlan = FloorPlan::new(40, 12, |column, _| Some(if column < 6 { 0.0 } else { 3.0 }));

  plan.add_floor(10, 10, |_, row| Some(8.0 + row as f32 * 0.2));
  plan.add_wall((20, 4), (21, 4));
  plan.add_link((6, 4), (5, 4));
  plan.add_link((6, 8), (5, 8));
  plan.add_link((5, 8), (6, 8));
  plan.build().1
}

/// Returns why a saved mesh with the word at `place` replaced by `value` is refused.
fn refuse_word(bytes: &[u8], place: usize, value: u32) -> String {
  let mut bytes: Vec<u8> = bytes.to_vec();

  bytes[place..place + 4].copy_from_slice(&value.to_le_bytes());

  NavigationMesh::restore_state(&bytes)
    .expect_err("a changed mesh is refused")
    .to_string()
}

#[test]
fn a_saved_mesh_is_restored_the_same() {
  let mesh: NavigationMesh = create_mesh();
  let empty: NavigationMesh = FloorPlan::default().build().1;

  assert_eq!(NavigationMesh::restore_state(&mesh.save_state()).unwrap(), mesh);
  assert_eq!(NavigationMesh::restore_state(&empty.save_state()).unwrap(), empty);
}

#[test]
fn the_builder_gives_the_mesh_of_its_revision() {
  assert_eq!(NavigationMeshBuilder::REVISION, 1);
  assert_eq!(
    u128::from_le_bytes(ContentKey::of(&create_mesh().save_state())),
    214303862919790063739610086222642122675,
    "the same cells give other bytes, so NavigationMeshBuilder::REVISION goes up with this number"
  );
}

#[test]
fn bytes_that_hold_no_whole_mesh_are_refused() {
  let mesh: NavigationMesh = create_mesh();
  let bytes: Vec<u8> = mesh.save_state();
  let polygon_starts: usize = HEADER + mesh.tile_starts.len() * 4;
  let vertices: usize = polygon_starts + mesh.polygon_starts.len() * 20;
  let corners: usize = vertices + mesh.vertices.len() * 12;
  let portals: usize = corners + mesh.corners.len() * 4;
  let links: usize = portals + mesh.portals.len() * 12;

  for length in [0, 4, HEADER - 1, HEADER, vertices, links + 4, bytes.len() - 1] {
    assert!(NavigationMesh::restore_state(&bytes[..length]).is_err(), "{length}");
  }

  assert!(NavigationMesh::restore_state(&[bytes.as_slice(), &[0]].concat()).is_err());
  assert!(refuse_word(&bytes, 0, NavigationMeshBuilder::REVISION + 1).contains("another revision"));
  // The number of tiles, far past the bytes.
  assert!(refuse_word(&bytes, 20, u32::MAX).contains("ends early"));
  assert!(refuse_word(&bytes, HEADER, 1).contains("its tiles"));
  assert!(refuse_word(&bytes, polygon_starts + 20, u32::MAX).contains("its polygons"));
  assert!(refuse_word(&bytes, vertices, f32::NAN.to_bits()).contains("not finite"));
  assert!(refuse_word(&bytes, corners, mesh.vertices.len() as u32).contains("off its polygons"));
  assert!(refuse_word(&bytes, portals, mesh.get_polygon_count() as u32).contains("off its polygons"));
  assert!(refuse_word(&bytes, links, 2).contains("no kind"));
  assert!(refuse_word(&bytes, links + 4, u32::MAX).contains("off its polygons"));
  assert!(refuse_word(&bytes, bytes.len() - 4, u32::MAX).contains("off its polygons"));
}
