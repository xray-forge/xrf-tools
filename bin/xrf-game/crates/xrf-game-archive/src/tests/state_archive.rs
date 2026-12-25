use std::time::Duration;

use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::archived::archived::Archived;
use crate::archived::state_handle::StateHandle;
use crate::archived::state_writer::StateWriter;
use crate::digest::digest_writer::DigestWriter;
use crate::digest::state_hasher::StateHasher;
use crate::encoding::state_encoder::StateEncoder;
use crate::encoding::state_read_mode::StateReadMode;
use crate::encoding::state_reader::StateReader;
use crate::reference::state_key::StateKey;
use crate::reference::state_keys::StateKeys;
use crate::{Archived as ArchivedDerive, StateReadNote};

/// Writes `value` as a save.
fn encode<T: Archived>(value: &T) -> Vec<u8> {
  let keys: StateKeys<'_> = StateKeys::default();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  value.write(&mut encoder);
  encoder.finish().expect("a save")
}

/// Reads a save of `bytes` in `mode`, with the notes a tolerant reading made.
fn decode<T: Archived>(bytes: &[u8], mode: StateReadMode) -> (T, Vec<String>) {
  let keys: StateKeys<'_> = StateKeys::default();
  let mut reader: StateReader<'_> = StateReader::new(bytes, mode, &keys).expect("a name table");
  let value: T = reader.read_whole().expect("a value");
  let notes: Vec<String> = reader.get_notes().iter().map(StateReadNote::to_string).collect();

  (value, notes)
}

#[derive(Debug, PartialEq, ArchivedDerive)]
struct Older {
  kept: u32,
  dropped: String,
}

#[derive(Debug, PartialEq, ArchivedDerive)]
struct Newer {
  kept: u32,
  #[archived(default = "Newer::default_added")]
  added: u16,
  #[archived(required)]
  vital: Option<u8>,
}

impl Newer {
  fn default_added() -> u16 {
    42
  }
}

#[derive(Debug, PartialEq, ArchivedDerive)]
struct Vital {
  #[archived(required)]
  vital: Option<u8>,
}

#[test]
fn reads_another_version_tolerantly_noting_each_difference_and_refuses_it_strictly() {
  let older: Vec<u8> = encode(&Older {
    kept: 7,
    dropped: String::from("gone"),
  });
  let keys: StateKeys<'_> = StateKeys::default();
  let mut strict: StateReader<'_> = StateReader::new(&older, StateReadMode::Strict, &keys).expect("a name table");

  assert!(strict.read_whole::<Vital>().is_err());

  #[derive(Debug, PartialEq, ArchivedDerive)]
  struct Kept {
    kept: u32,
    #[archived(default = "Newer::default_added")]
    added: u16,
  }

  let mut strict: StateReader<'_> = StateReader::new(&older, StateReadMode::Strict, &keys).expect("a name table");

  assert!(
    strict.read_whole::<Kept>().is_err(),
    "a strict reading refuses a field it does not know"
  );

  let (read, notes): (Kept, Vec<String>) = decode(&older, StateReadMode::Tolerant);

  assert_eq!(read, Kept { kept: 7, added: 42 });
  assert_eq!(notes.len(), 2, "{notes:?}");

  let mut tolerant: StateReader<'_> = StateReader::new(&older, StateReadMode::Tolerant, &keys).expect("a name table");

  assert!(
    tolerant.read_whole::<Newer>().is_err(),
    "a required field is refused even tolerantly"
  );
}

#[derive(Clone, Copy, Debug, PartialEq, ArchivedDerive)]
enum Stance {
  #[archived(tag = 0)]
  Standing,
  #[archived(tag = 3)]
  Crouching { depth: f32, is_low: bool },
}

#[derive(Debug, PartialEq, ArchivedDerive)]
struct Walker {
  stances: Vec<Stance>,
  controller: StateHandle<u32>,
  #[archived(derived = "the stances counted, rebuilt by its owner")]
  count: usize,
  #[archived(transient = "a scratch of the step")]
  scratch: Vec<u8>,
}

#[test]
fn writes_variants_by_name_and_digests_them_by_tag_and_handles_by_presence() {
  let walker: Walker = Walker {
    stances: vec![
      Stance::Standing,
      Stance::Crouching {
        depth: 0.5,
        is_low: true,
      },
    ],
    controller: StateHandle::Bound(17),
    count: 2,
    scratch: vec![1, 2],
  };
  let (read, notes): (Walker, Vec<String>) = decode(&encode(&walker), StateReadMode::Strict);

  assert!(notes.is_empty());
  assert_eq!(read.stances, walker.stances);
  assert_eq!(
    (read.controller, read.count, read.scratch.len()),
    (StateHandle::Unbound, 0, 0)
  );

  let mut expected: StateHasher = StateHasher::default();

  expected.write_length(2);
  expected.write_tag(0);
  expected.write_tag(3);
  expected.write_value(&0.5_f32);
  expected.write_value(&true);
  expected.write_value(&true);
  expected.write_value(&2_usize);

  assert_eq!(StateHasher::hash_of(&walker), expected.get_hash());

  let renumbered: Walker = Walker {
    controller: StateHandle::Bound(18),
    scratch: Vec::new(),
    ..walker
  };

  assert_eq!(StateHasher::hash_of(&renumbered), expected.get_hash());
}

#[derive(Clone, Debug, PartialEq, ArchivedDerive)]
enum Place {
  #[archived(tag = 0)]
  Slot(u8),
  #[archived(tag = 1)]
  Pair(u16, bool),
  #[archived(tag = 2)]
  Ruck,
}

#[derive(Debug, PartialEq, ArchivedDerive)]
struct Blob {
  places: Vec<Place>,
  #[archived(bytes)]
  saved: Vec<u8>,
}

/// A tuple variant writes its fields in order inside the variant and digests them after its tag; a byte blob writes
/// whole and digests its length then its bytes, as a list of bytes would.
#[test]
fn writes_tuple_variants_in_order_and_byte_blobs_whole() {
  let blob: Blob = Blob {
    places: vec![Place::Slot(3), Place::Pair(7, true), Place::Ruck],
    saved: vec![1, 2, 3, 250],
  };
  let bytes: Vec<u8> = encode(&blob);
  let (read, notes): (Blob, Vec<String>) = decode(&bytes, StateReadMode::Strict);
  let mut expected: StateHasher = StateHasher::default();

  expected.write_length(3);
  expected.write_tag(0);
  expected.write_value(&3_u8);
  expected.write_tag(1);
  expected.write_value(&7_u16);
  expected.write_value(&true);
  expected.write_tag(2);
  expected.write_value(&vec![1_u8, 2, 3, 250]);

  assert!(notes.is_empty());
  assert_eq!(read, blob);
  assert_eq!(StateHasher::hash_of(&blob), expected.get_hash());
  assert!(
    bytes.len()
      < encode(&Blob {
        saved: vec![1; 64],
        ..read
      })
      .len()
  );
}

#[derive(Debug, PartialEq, ArchivedDerive)]
enum OldKind {
  #[archived(tag = 0)]
  Walker,
}

#[derive(Debug, PartialEq, ArchivedDerive)]
struct OldShape {
  count: u32,
  #[archived(required)]
  kind: OldKind,
}

#[derive(Debug, PartialEq, ArchivedDerive)]
enum NewKind {
  #[archived(tag = 0, renamed_from = "Walker", renamed_from = "Stroller")]
  Wanderer,
}

#[derive(Debug, PartialEq, ArchivedDerive)]
struct NewShape {
  #[archived(renamed_from = "count")]
  total: u32,
  #[archived(required)]
  kind: NewKind,
}

/// A field or variant renamed since a save was written reads back from its old name, strictly, so a rename needs no
/// migration.
#[test]
fn reads_a_renamed_field_and_variant_from_their_old_names() {
  let bytes: Vec<u8> = encode(&OldShape {
    count: 7,
    kind: OldKind::Walker,
  });
  let (read, notes): (NewShape, Vec<String>) = decode(&bytes, StateReadMode::Strict);

  assert!(notes.is_empty());
  assert_eq!(
    read,
    NewShape {
      total: 7,
      kind: NewKind::Wanderer,
    }
  );
}

/// A table of effects by key, standing in for the game's.
struct Effects(Vec<&'static str>);

impl crate::reference::state_key_space::StateKeySpace for Effects {
  fn get_space(&self) -> &'static str {
    "effects"
  }

  fn find_key(&self, index: u32) -> Option<&str> {
    self.0.get(index as usize).copied()
  }

  fn find_index(&self, key: &str) -> Option<u32> {
    self.0.iter().position(|it| *it == key).map(|index| index as u32)
  }

  fn get_count(&self) -> u32 {
    self.0.len() as u32
  }
}

/// An effect id, written by its key.
#[derive(Clone, Copy, Debug, PartialEq)]
struct EffectRef(u32);

impl Archived for EffectRef {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_key("effects", StateKey::fixed(self.0));
  }

  fn read(reader: &mut StateReader<'_>) -> xrf_error::XrfResult<Self> {
    reader.read_key("effects").map(|key| Self(key.get_index()))
  }
}

#[derive(Debug, PartialEq, ArchivedDerive)]
struct Afflicted {
  #[archived(required)]
  effect: EffectRef,
  seconds: f32,
}

#[derive(Debug, PartialEq, ArchivedDerive)]
struct Afflictions {
  rows: Vec<Afflicted>,
  bare: Vec<EffectRef>,
  by_effect: xrf_collections::BTreeMap<u32, Afflicted>,
  after: u32,
}

/// An entry naming an effect the game no longer has is dropped, noted, by a tolerant reader, whatever it framed and
/// wherever it stood, the rest read whole; a strict reader refuses it.
#[test]
fn drops_an_entry_naming_a_key_the_game_no_longer_has() {
  let saved: Effects = Effects(vec!["bleeding", "psy", "radiation"]);
  let current: Effects = Effects(vec!["radiation", "bleeding"]);
  let afflicted = |effect: u32, seconds: f32| Afflicted {
    effect: EffectRef(effect),
    seconds,
  };
  let afflictions: Afflictions = Afflictions {
    rows: vec![afflicted(0, 1.0), afflicted(1, 2.0), afflicted(2, 3.0)],
    bare: vec![EffectRef(1), EffectRef(2)],
    by_effect: [(7, afflicted(1, 4.0)), (8, afflicted(0, 5.0))].into(),
    after: 9,
  };
  let saved_keys: StateKeys<'_> = StateKeys::default().with(&saved);
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&saved_keys);

  afflictions.write(&mut encoder);

  let bytes: Vec<u8> = encoder.finish().expect("a save");
  let keys: StateKeys<'_> = StateKeys::default().with(&current);
  let mut reader: StateReader<'_> = StateReader::new(&bytes, StateReadMode::Tolerant, &keys).expect("a name table");
  let read: Afflictions = reader.read_whole().expect("a value");

  assert_eq!(
    read,
    Afflictions {
      rows: vec![afflicted(1, 1.0), afflicted(0, 3.0)],
      bare: vec![EffectRef(0)],
      by_effect: [(8, afflicted(1, 5.0))].into(),
      after: 9,
    }
  );
  assert_eq!(
    reader
      .get_notes()
      .iter()
      .map(ToString::to_string)
      .collect::<Vec<String>>(),
    vec!["An entry naming effects 'psy', which the game no longer has, is dropped"; 3]
  );

  let mut strict: StateReader<'_> = StateReader::new(&bytes, StateReadMode::Strict, &keys).expect("a name table");

  assert!(strict.read_whole::<Afflictions>().is_err());
}

/// A table that grew or was reordered moves an entry's index, never what the digest takes for it.
#[test]
fn digests_a_named_key_the_same_wherever_its_table_puts_it() {
  let digest = |key: StateKey| {
    let mut hasher: StateHasher = StateHasher::default();

    DigestWriter::new(&mut hasher).write_key("effects", key);
    hasher.get_hash()
  };

  assert_eq!(digest(StateKey::named(0, "psy")), digest(StateKey::named(7, "psy")));
  assert_ne!(
    digest(StateKey::named(0, "psy")),
    digest(StateKey::named(0, "bleeding"))
  );
}

/// One field of each form a save writes a value in.
#[derive(ArchivedDerive)]
struct Wires {
  count: u32,
  offset: i16,
  weight: f32,
  ratio: f64,
  label: String,
  #[archived(bytes)]
  saved: Vec<u8>,
  #[archived(required)]
  effect: EffectRef,
  #[archived(required)]
  stance: Stance,
  places: Vec<Place>,
  position: Vec3,
  controller: StateHandle<u32>,
  elapsed: Duration,
  #[archived(required)]
  class: ClsId,
}

/// Pins the bytes a save writes for one field of each wire form: a varint, a zigzagged negative, an `f32`'s and an
/// `f64`'s bits, text, a byte blob, a key by its name, struct, tuple and unit variants by their names, a sequence, an
/// array, a held handle, a `Duration` and a class by its name. The bytes expected are the name table, the value's
/// length, then each field's header and value on a line of its own.
#[test]
fn writes_each_wire_form_as_the_bytes_a_save_holds() {
  let effects: Effects = Effects(vec!["bleeding", "psy"]);
  let keys: StateKeys<'_> = StateKeys::default().with(&effects);
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  Wires {
    count: 300,
    offset: -3,
    weight: 1.5,
    ratio: -0.25,
    label: String::from("walker"),
    saved: vec![1, 250],
    effect: EffectRef(1),
    stance: Stance::Crouching {
      depth: 0.5,
      is_low: true,
    },
    places: vec![Place::Pair(7, true), Place::Ruck],
    position: Vec3::new(1.0, -2.0, 0.5),
    controller: StateHandle::Bound(17),
    elapsed: Duration::from_micros(1_500_250),
    class: ClsId::SActor,
  }
  .write(&mut encoder);

  let bytes: Vec<u8> = encoder.finish().expect("a save");

  assert_eq!(
    bytes,
    b"\
    \x15\x05count\x06offset\x06weight\x05ratio\x05label\x05saved\x06effect\x03psy\x06stance\x09Crouching\x05depth\
    \x06is_low\x06places\x04Pair\x04Ruck\x08position\x0acontroller\x07elapsed\x07seconds\x0bnanoseconds\x05class\
    \x59\
    \x00\xac\x02\
    \x04\x05\
    \x09\x00\x00\xc0\x3f\
    \x0e\x00\x00\x00\x00\x00\x00\xd0\xbf\
    \x13\x06walker\
    \x17\x02\x01\xfa\
    \x18\x07\
    \x23\x09\x09\x07\x29\x00\x00\x00\x3f\x2c\x01\
    \x33\x07\x02\x03\x0d\x07\x01\x01\x0e\
    \x3f\x0d\x03\x00\x00\x80\x3f\x00\x00\x00\xc0\x00\x00\x00\x3f\
    \x40\x01\
    \x47\x08\x48\x01\x4c\x90\xeb\xc4\xee\x01\
    \x53\x07S_ACTOR"
  );
}
