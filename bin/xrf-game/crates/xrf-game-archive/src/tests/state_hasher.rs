use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use xrf_math::glam::{Quat, Vec3};

use crate::archived::archived::Archived;
use crate::digest::state_hasher::StateHasher;

fn hash_of<T: Archived>(value: &T) -> u64 {
  StateHasher::hash_of(value)
}

/// Returns the hash of `first` then `second` fed into one hasher, as two fields of a state are.
fn hash_of_pair<A: Archived, B: Archived>(first: &A, second: &B) -> u64 {
  let mut hasher: StateHasher = StateHasher::default();

  hasher.write_value(first);
  hasher.write_value(second);

  hasher.get_hash()
}

fn hash_of_bytes(bytes: &[u8]) -> u64 {
  let mut hasher: StateHasher = StateHasher::default();

  hasher.write_bytes(bytes);

  hasher.get_hash()
}

/// The values every recording's digests rest on: a change here moves every digest.
#[test]
fn pins_the_hash_of_nothing_a_byte_and_more_than_a_word() {
  assert_eq!(StateHasher::default().get_hash(), PINNED_EMPTY);
  assert_eq!(hash_of_bytes(b"a"), PINNED_A);
  assert_eq!(hash_of_bytes(b"stalker_zaton"), PINNED_LONGER);
}

const PINNED_EMPTY: u64 = 0x832f_f0d4_5093_5050;
const PINNED_A: u64 = 0x71f5_4ed1_5c2c_7cc8;
const PINNED_LONGER: u64 = 0xeeae_b0d4_dcd7_d269;

#[test]
fn hashes_the_byte_stream_whatever_writes_it_arrives_in() {
  let bytes: Vec<u8> = (0..=40).collect();
  let whole: u64 = hash_of_bytes(&bytes);

  for split in [
    &[1, 2, 3, 4, 5, 6, 7][..],
    &[1, 7, 8, 9],
    &[3, 3, 3, 3, 3],
    &[16, 1],
    &[0, 40],
  ] {
    let mut hasher: StateHasher = StateHasher::default();
    let mut rest: &[u8] = &bytes;

    for size in split {
      let (head, tail): (&[u8], &[u8]) = rest.split_at(*size);

      hasher.write_bytes(head);
      rest = tail;
    }

    hasher.write_bytes(rest);
    assert_eq!(hasher.get_hash(), whole, "split as {split:?}");
  }
}

#[test]
fn tells_trailing_zeros_apart_by_the_count_of_bytes() {
  assert_ne!(hash_of_bytes(b""), hash_of_bytes(&[0]));
  assert_ne!(hash_of_bytes(b"a"), hash_of_bytes(b"a\0"));
  assert_ne!(hash_of_bytes(&[0; 8]), hash_of_bytes(&[0; 16]));
}

#[test]
fn reads_the_hash_without_ending_the_stream() {
  let mut hasher: StateHasher = StateHasher::default();

  hasher.write_bytes(b"abc");

  let midway: u64 = hasher.get_hash();

  hasher.write_bytes(b"defghij");
  assert_eq!(midway, hash_of_bytes(b"abc"));
  assert_eq!(hasher.get_hash(), hash_of_bytes(b"abcdefghij"));
}

#[test]
fn writes_integers_as_their_little_endian_bytes_and_lengths_as_u64s() {
  assert_eq!(hash_of(&0x0102_u16), hash_of_bytes(&[0x02, 0x01]));
  assert_eq!(hash_of(&-2_i32), hash_of_bytes(&[0xfe, 0xff, 0xff, 0xff]));
  assert_eq!(hash_of(&vec![7_u8]), hash_of_bytes(&[1, 0, 0, 0, 0, 0, 0, 0, 7]));
  assert_eq!(hash_of(&true), hash_of_bytes(&[1]));
  assert_eq!(hash_of(&false), hash_of_bytes(&[0]));
  assert_eq!(
    hash_of(&String::from("ab")),
    hash_of_bytes(&[2, 0, 0, 0, 0, 0, 0, 0, b'a', b'b'])
  );
}

#[test]
fn tells_text_split_differently_apart_by_its_lengths() {
  assert_ne!(
    hash_of_pair(&String::from("ab"), &String::from("c")),
    hash_of_pair(&String::from("a"), &String::from("bc"))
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
    hash_of_pair(&None::<u32>, &Some(0_u32)),
    hash_of_pair(&Some(0_u32), &None::<u32>)
  );
}

/// Negative zero differs from zero for later steps, so they digest apart; NaN payloads vary by machine, so every NaN
/// digests the same.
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
