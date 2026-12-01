use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use xrf_math::glam::{Quat, Vec3};

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

fn hash_of<T: StateDigest + ?Sized>(value: &T) -> u64 {
  StateHasher::hash_of(value)
}

#[test]
fn hashes_bytes_as_fnv_1a_of_64_bits() {
  let mut hasher: StateHasher = StateHasher::default();

  assert_eq!(hasher.get_hash(), StateHasher::OFFSET_BASIS);

  // FNV-1a's published 64-bit value of "a".
  hasher.write_bytes(b"a");
  assert_eq!(hasher.get_hash(), 0xaf63_dc4c_8601_ec8c);
}

#[test]
fn writes_integers_as_their_little_endian_bytes_and_lengths_as_u64s() {
  let bytes = |bytes: &[u8]| -> u64 {
    let mut hasher: StateHasher = StateHasher::default();

    hasher.write_bytes(bytes);

    hasher.get_hash()
  };

  assert_eq!(hash_of(&0x0102_u16), bytes(&[0x02, 0x01]));
  assert_eq!(hash_of(&-2_i32), bytes(&[0xfe, 0xff, 0xff, 0xff]));
  assert_eq!(hash_of(&3_usize), hash_of(&3_u64));
  assert_eq!(hash_of(&true), bytes(&[1]));
  assert_eq!(hash_of(&false), bytes(&[0]));
  assert_eq!(hash_of("ab"), bytes(&[2, 0, 0, 0, 0, 0, 0, 0, b'a', b'b']));
}

#[test]
fn tells_text_split_differently_apart_by_its_lengths() {
  assert_ne!(
    hash_of(&(String::from("ab"), String::from("c"))),
    hash_of(&(String::from("a"), String::from("bc")))
  );
  assert_ne!(
    hash_of(&vec![vec![1_u8], vec![2, 3]]),
    hash_of(&vec![vec![1_u8, 2], vec![3]])
  );
  assert_ne!(hash_of(&Vec::<u8>::new()), hash_of(&vec![0_u8]));
}

#[test]
fn tells_none_from_some_zero() {
  assert_ne!(hash_of(&None::<u32>), hash_of(&Some(0_u32)));
  assert_ne!(hash_of(&Some(0_u32)), hash_of(&Some(1_u32)));
  assert_ne!(
    hash_of(&(None::<u32>, Some(0_u32))),
    hash_of(&(Some(0_u32), None::<u32>))
  );
}

/// A negative zero is another value than zero, which a later step may read differently, so the two digest apart; a
/// NaN's payload is not promised alike by every machine, so every NaN digests as one.
#[test]
fn digests_floats_by_their_bits_and_every_nan_as_one() {
  assert_ne!(hash_of(&-0.0_f32), hash_of(&0.0_f32));
  assert_ne!(hash_of(&-0.0_f64), hash_of(&0.0_f64));
  assert_eq!(hash_of(&1.5_f32), hash_of(&1.5_f32.to_bits()));

  let quiet: f32 = f32::from_bits(0x7fc0_0001);
  let negative: f32 = f32::from_bits(0xffc0_0000);

  assert!(quiet.is_nan() && negative.is_nan());
  assert_eq!(hash_of(&quiet), hash_of(&f32::NAN));
  assert_eq!(hash_of(&negative), hash_of(&f32::NAN));
  assert_eq!(hash_of(&f64::from_bits(0x7ff8_0000_0000_0001)), hash_of(&f64::NAN));
  assert_ne!(hash_of(&f32::NAN), hash_of(&0.0_f32));
}

#[test]
fn digests_a_duration_by_its_seconds_and_nanoseconds() {
  assert_ne!(hash_of(&Duration::from_secs(1)), hash_of(&Duration::from_nanos(1)));
  assert_ne!(
    hash_of(&Duration::from_millis(265)),
    hash_of(&Duration::from_millis(266))
  );
}

#[test]
fn digests_vectors_and_rotations_component_by_component() {
  assert_ne!(hash_of(&Vec3::new(1.0, 2.0, 3.0)), hash_of(&Vec3::new(3.0, 2.0, 1.0)));
  assert_eq!(hash_of(&Vec3::new(1.0, 2.0, 3.0)), hash_of(&[1.0_f32, 2.0, 3.0]));
  assert_eq!(hash_of(&Quat::IDENTITY), hash_of(&[0.0_f32, 0.0, 0.0, 1.0]));
}

#[test]
fn digests_ordered_sets_and_maps_alike_whatever_order_they_were_filled_in() {
  let forward: BTreeSet<u32> = [1, 2, 3].into_iter().collect();
  let backward: BTreeSet<u32> = [3, 2, 1].into_iter().collect();
  let map: BTreeMap<u8, u32> = [(1, 10), (2, 20)].into_iter().collect();
  let swapped: BTreeMap<u8, u32> = [(1, 20), (2, 10)].into_iter().collect();

  assert_eq!(hash_of(&forward), hash_of(&backward));
  assert_ne!(hash_of(&map), hash_of(&swapped));
}
