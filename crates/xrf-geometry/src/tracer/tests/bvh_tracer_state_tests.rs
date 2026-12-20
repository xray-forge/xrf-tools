use xrf_error::XrfResult;
use xrf_math::glam::Vec3;

use crate::ray::ray::Ray;
use crate::tests::test_random::TestRandom;
use crate::tracer::bvh::bvh_tracer::BvhTracer;
use crate::tracer::tests::fixtures::{every_hit, soup};
use crate::tracer::tracer::Tracer;
use crate::triangle::triangle::Triangle;

/// Bytes before a saved hierarchy's planes, a node's planes, and all of a node's fields.
const HEADER_BYTES: usize = 16;
const PLANE_BYTES: usize = 192;
const NODE_BYTES: usize = 225;

fn saved(triangles: &[Triangle]) -> Vec<u8> {
  BvhTracer::of_triangles(triangles.to_vec()).save_hierarchy()
}

fn restore(triangles: &[Triangle], bytes: &[u8]) -> XrfResult<BvhTracer> {
  BvhTracer::restore_hierarchy(triangles.len(), |face| triangles[face as usize], bytes)
}

fn refusal(triangles: &[Triangle], bytes: &[u8]) -> String {
  restore(triangles, bytes)
    .err()
    .expect("the hierarchy is refused")
    .to_string()
}

#[test]
fn restores_a_tracer_answering_as_the_one_built() {
  let mut random: TestRandom = TestRandom::new(7);
  let triangles: Vec<Triangle> = soup(3000, 50.0, &mut random);
  let built: BvhTracer = BvhTracer::of_triangles(triangles.clone());
  let restored: BvhTracer = restore(&triangles, &built.save_hierarchy()).expect("the hierarchy restores");

  assert_eq!(restored.save_hierarchy(), built.save_hierarchy());

  for face in 0..triangles.len() as u32 {
    assert_eq!(restored.get_triangle(face), triangles[face as usize]);
  }

  for _ in 0..200 {
    let ray: Ray = Ray::new(random.point(60.0), random.direction(), 100.0);

    assert_eq!(restored.get_nearest_hit(&ray), built.get_nearest_hit(&ray));
    assert_eq!(every_hit(&restored, &ray), every_hit(&built, &ray));
  }
}

#[test]
fn restores_an_empty_tracer() {
  let restored: BvhTracer = restore(&[], &saved(&[])).expect("the hierarchy restores");

  assert_eq!(restored.get_face_count(), 0);
  assert_eq!(restored.get_nearest_hit(&Ray::new(Vec3::ZERO, Vec3::NEG_Y, 10.0)), None);
}

#[test]
fn refuses_a_hierarchy_of_another_revision_or_face_count() {
  let triangles: Vec<Triangle> = soup(100, 10.0, &mut TestRandom::new(3));
  let mut bytes: Vec<u8> = saved(&triangles);

  assert!(refusal(&triangles[..99], &bytes).contains("another count of faces"));

  bytes[0] ^= 1;

  assert!(refusal(&triangles, &bytes).contains("another revision"));
}

#[test]
fn refuses_a_hierarchy_ending_early_or_running_on() {
  let triangles: Vec<Triangle> = soup(100, 10.0, &mut TestRandom::new(4));
  let mut bytes: Vec<u8> = saved(&triangles);

  assert!(refusal(&triangles, &bytes[..bytes.len() - 1]).contains("ends early"));

  bytes.push(0);

  assert!(refusal(&triangles, &bytes).contains("runs on"));
}

/// Where `bytes`, saved over 100 faces, holds its blocks' faces.
fn find_faces(bytes: &[u8]) -> usize {
  let node_count: usize = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;

  HEADER_BYTES + node_count * NODE_BYTES
}

#[test]
fn refuses_a_node_naming_itself() {
  let triangles: Vec<Triangle> = soup(100, 10.0, &mut TestRandom::new(5));
  let mut bytes: Vec<u8> = saved(&triangles);
  let node_count: usize = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
  // The root's first child, which it always holds, made the root itself.
  let first_child: usize = HEADER_BYTES + node_count * PLANE_BYTES;

  bytes[first_child..first_child + 4].copy_from_slice(&0_u32.to_le_bytes());

  assert!(refusal(&triangles, &bytes).contains("outside its tree"));
}

#[test]
fn refuses_a_face_it_does_not_hold_once() {
  let triangles: Vec<Triangle> = soup(100, 10.0, &mut TestRandom::new(6));
  let bytes: Vec<u8> = saved(&triangles);
  let first_face: usize = find_faces(&bytes);
  let second_face: u32 = u32::from_le_bytes(bytes[first_face + 4..first_face + 8].try_into().unwrap());
  let with = |face: u32| {
    let mut changed: Vec<u8> = bytes.clone();

    changed[first_face..first_face + 4].copy_from_slice(&face.to_le_bytes());
    changed
  };

  assert!(refusal(&triangles, &with(100)).contains("does not hold"));
  assert!(refusal(&triangles, &with(second_face)).contains("twice"));
  assert!(refusal(&triangles, &with(u32::MAX)).contains("does not hold"));
}
