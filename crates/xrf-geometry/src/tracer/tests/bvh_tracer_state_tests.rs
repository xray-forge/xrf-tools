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

fn refusal(triangles: Vec<Triangle>, bytes: &[u8]) -> String {
  BvhTracer::restore_hierarchy(triangles, bytes)
    .err()
    .expect("the hierarchy is refused")
    .to_string()
}

#[test]
fn restores_a_tracer_answering_as_the_one_built() {
  let mut random: TestRandom = TestRandom::new(7);
  let triangles: Vec<Triangle> = soup(3000, 50.0, &mut random);
  let built: BvhTracer = BvhTracer::of_triangles(triangles.clone());
  let restored: BvhTracer =
    BvhTracer::restore_hierarchy(triangles, &built.save_hierarchy()).expect("the hierarchy restores");

  assert_eq!(restored.save_hierarchy(), built.save_hierarchy());

  for _ in 0..200 {
    let ray: Ray = Ray::new(random.point(60.0), random.direction(), 100.0);

    assert_eq!(restored.get_nearest_hit(&ray), built.get_nearest_hit(&ray));
    assert_eq!(every_hit(&restored, &ray), every_hit(&built, &ray));
  }
}

#[test]
fn restores_an_empty_tracer() {
  let restored: BvhTracer = BvhTracer::restore_hierarchy(Vec::new(), &saved(&[])).expect("the hierarchy restores");

  assert_eq!(restored.get_face_count(), 0);
  assert_eq!(restored.get_nearest_hit(&Ray::new(Vec3::ZERO, Vec3::NEG_Y, 10.0)), None);
}

#[test]
fn refuses_a_hierarchy_of_another_revision_or_face_count() {
  let triangles: Vec<Triangle> = soup(100, 10.0, &mut TestRandom::new(3));
  let mut bytes: Vec<u8> = saved(&triangles);

  assert!(refusal(triangles[..99].to_vec(), &bytes).contains("another count of faces"));

  bytes[0] ^= 1;

  assert!(refusal(triangles, &bytes).contains("another revision"));
}

#[test]
fn refuses_a_hierarchy_ending_early_or_running_on() {
  let triangles: Vec<Triangle> = soup(100, 10.0, &mut TestRandom::new(4));
  let mut bytes: Vec<u8> = saved(&triangles);

  assert!(refusal(triangles.clone(), &bytes[..bytes.len() - 1]).contains("ends early"));

  bytes.push(0);

  assert!(refusal(triangles, &bytes).contains("runs on"));
}

#[test]
fn refuses_a_node_naming_itself_or_a_face_it_does_not_hold() {
  let triangles: Vec<Triangle> = soup(100, 10.0, &mut TestRandom::new(5));
  let bytes: Vec<u8> = saved(&triangles);
  let node_count: usize = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
  // The root's first child, which it always holds, made the root itself.
  let mut looping: Vec<u8> = bytes.clone();
  let first_child: usize = HEADER_BYTES + node_count * PLANE_BYTES;

  looping[first_child..first_child + 4].copy_from_slice(&0_u32.to_le_bytes());

  assert!(refusal(triangles.clone(), &looping).contains("outside its tree"));

  let mut unheld: Vec<u8> = bytes;
  let first_face: usize = HEADER_BYTES + node_count * NODE_BYTES;

  unheld[first_face..first_face + 4].copy_from_slice(&100_u32.to_le_bytes());

  assert!(refusal(triangles, &unheld).contains("does not hold"));
}
