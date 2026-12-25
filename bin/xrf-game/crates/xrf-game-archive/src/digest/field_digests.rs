use xrf_collections::HashMap;

use crate::archived::state_writer::StateWriter;
use crate::digest::digest_writer::DigestWriter;
use crate::digest::state_hasher::StateHasher;
use crate::reference::state_key::StateKey;

/// A digest kept for each field apart, by its path of names from the root (`world.stores.movers`), beside the whole
/// digest of the same values: two states that digest apart tell which fields they part in. Each value is taken as the
/// digest takes it, so the whole is the [`StateHasher`] digest of everything written.
///
/// With no depth a path runs to the leaf: the items of a list, set or map fold into their field's, and a variant's
/// payload goes under its name (`driver.Some`). Slower than the digest, for a check that already failed to name what to
/// look at.
///
/// At a depth (`at_depth`) a path holds at most that many field names and is named through structs alone: what a list,
/// set, map or variant holds folds into the field holding it (`level.graph_level`, never `.Some`), so every state of a
/// type names the same fields in the same order. A path changes only where a field within the depth begins or ends,
/// and the field written to is kept between, so a value written costs no lookup.
#[derive(Debug, Default)]
pub struct FieldDigests {
  /// Most field names a path holds; `None` to run each path to its leaf.
  depth: Option<usize>,
  /// Levels from the root to the value written next.
  levels: Vec<FieldLevel>,
  /// The names of the levels a path traces, joined: the field of the value written next.
  path: String,
  /// Each field's digest, in the order the fields were first written.
  fields: Vec<FieldDigest>,
  /// Index into `fields` of each path.
  indexes: HashMap<String, usize>,
  /// Index into `fields` of `path`; `None` until a value is written there after the path changed.
  current: Option<usize>,
  /// Digest of every value written, whatever its field.
  whole: StateHasher,
}

/// One field's digest, by its path.
#[derive(Debug)]
struct FieldDigest {
  path: String,
  hasher: StateHasher,
}

/// One level of the walk down to the value written next.
#[derive(Clone, Copy, Debug)]
enum FieldLevel {
  /// A struct's field, empty until the struct names its first.
  Field(&'static str),
  /// An enum's variant, by name.
  Variant(&'static str),
  /// The items of a list, set or map.
  Sequence,
}

impl FieldDigests {
  /// Creates the digests of fields named to `depth` field names at most.
  pub fn at_depth(depth: usize) -> Self {
    Self {
      depth: Some(depth),
      ..Self::default()
    }
  }

  /// Returns the digest of every value written, as one [`StateHasher`] fed the same values returns it.
  pub fn get_whole(&self) -> u64 {
    self.whole.get_hash()
  }

  /// Returns the digest of the field at `path`; `None` when nothing was written there.
  pub fn get_hash(&self, path: &str) -> Option<u64> {
    self
      .indexes
      .get(path)
      .map(|index| self.fields[*index].hasher.get_hash())
  }

  /// Lists the paths written, in the order each was first written.
  pub fn list_paths(&self) -> impl Iterator<Item = &str> {
    self.fields.iter().map(|field| field.path.as_str())
  }

  /// Returns the paths whose values `self` and `other` took apart, or only one of them took, in path order.
  pub fn find_differences<'a>(&'a self, other: &'a Self) -> Vec<&'a str> {
    let mut paths: Vec<&str> = self
      .fields
      .iter()
      .filter(|field| other.get_hash(&field.path) != Some(field.hasher.get_hash()))
      .map(|field| field.path.as_str())
      .chain(other.list_paths().filter(|path| !self.indexes.contains_key(*path)))
      .collect();

    paths.sort_unstable();
    paths
  }

  /// Writes one value, as `write` writes it, into the whole digest and the digest of the field written to now.
  fn feed(&mut self, write: impl Fn(&mut DigestWriter<'_>)) {
    write(&mut DigestWriter::new(&mut self.whole));

    let index: usize = self.select();

    write(&mut DigestWriter::new(&mut self.fields[index].hasher));
  }

  /// Returns the index of the field written to now, its digest started at its first value.
  fn select(&mut self) -> usize {
    if let Some(index) = self.current {
      return index;
    }

    let index: usize = match self.indexes.get(&self.path) {
      Some(index) => *index,
      None => {
        self.fields.push(FieldDigest {
          path: self.path.clone(),
          hasher: StateHasher::default(),
        });
        self.indexes.insert(self.path.clone(), self.fields.len() - 1);
        self.fields.len() - 1
      }
    };

    self.current = Some(index);

    index
  }

  /// Returns whether the level at `index` is one a path traces, so a change of it changes the path: every level to the
  /// leaf, or at a depth a field below it, under fields alone.
  fn is_traced(&self, index: usize) -> bool {
    match self.depth {
      None => true,
      Some(depth) => {
        index < depth
          && self.levels[..index]
            .iter()
            .all(|level| matches!(level, FieldLevel::Field(_)))
      }
    }
  }

  /// Joins the names of the levels a path traces into `path` after one of them changed.
  fn retrace(&mut self) {
    let Self {
      depth,
      levels,
      path,
      current,
      ..
    } = self;
    let mut traced: usize = 0;

    path.clear();
    *current = None;

    for level in levels.iter() {
      let name: &str = match (level, *depth) {
        (FieldLevel::Field(name), _) | (FieldLevel::Variant(name), None) => name,
        (FieldLevel::Sequence, None) => continue,
        (FieldLevel::Variant(_) | FieldLevel::Sequence, Some(_)) => break,
      };

      if depth.is_some_and(|depth| traced == depth) {
        break;
      }

      traced += 1;

      if name.is_empty() {
        continue;
      }

      if !path.is_empty() {
        path.push('.');
      }

      path.push_str(name);
    }
  }
}

impl StateWriter for FieldDigests {
  fn is_digest(&self) -> bool {
    true
  }

  fn write_u8(&mut self, value: u8) {
    self.feed(|writer| writer.write_u8(value));
  }

  fn write_u16(&mut self, value: u16) {
    self.feed(|writer| writer.write_u16(value));
  }

  fn write_u32(&mut self, value: u32) {
    self.feed(|writer| writer.write_u32(value));
  }

  fn write_u64(&mut self, value: u64) {
    self.feed(|writer| writer.write_u64(value));
  }

  fn write_i8(&mut self, value: i8) {
    self.feed(|writer| writer.write_i8(value));
  }

  fn write_i16(&mut self, value: i16) {
    self.feed(|writer| writer.write_i16(value));
  }

  fn write_i32(&mut self, value: i32) {
    self.feed(|writer| writer.write_i32(value));
  }

  fn write_i64(&mut self, value: i64) {
    self.feed(|writer| writer.write_i64(value));
  }

  fn write_length(&mut self, value: usize) {
    self.feed(|writer| writer.write_length(value));
  }

  fn write_bool(&mut self, value: bool) {
    self.feed(|writer| writer.write_bool(value));
  }

  fn write_f32(&mut self, value: f32) {
    self.feed(|writer| writer.write_f32(value));
  }

  fn write_f64(&mut self, value: f64) {
    self.feed(|writer| writer.write_f64(value));
  }

  fn write_str(&mut self, value: &str) {
    self.feed(|writer| writer.write_str(value));
  }

  fn write_bytes(&mut self, value: &[u8]) {
    self.feed(|writer| writer.write_bytes(value));
  }

  fn write_key(&mut self, space: &'static str, key: StateKey) {
    self.feed(|writer| writer.write_key(space, key));
  }

  fn begin_struct(&mut self) {
    self.levels.push(FieldLevel::Field(""));
  }

  fn write_field(&mut self, name: &'static str) {
    let Some(index) = self.levels.len().checked_sub(1) else {
      return;
    };

    self.levels[index] = FieldLevel::Field(name);

    if self.is_traced(index) {
      self.retrace();
    }
  }

  fn end_struct(&mut self) {
    self.levels.pop();

    if self.is_traced(self.levels.len()) {
      self.retrace();
    }
  }

  fn begin_sequence(&mut self, length: usize) {
    self.feed(|writer| writer.begin_sequence(length));
    self.levels.push(FieldLevel::Sequence);
  }

  fn end_sequence(&mut self) {
    self.levels.pop();
  }

  fn begin_array(&mut self, _length: usize) {}

  fn end_array(&mut self) {}

  fn begin_variant(&mut self, name: &'static str, tag: u8) {
    self.feed(|writer| writer.begin_variant(name, tag));
    self.levels.push(FieldLevel::Variant(name));

    if self.depth.is_none() {
      self.retrace();
    }
  }

  fn end_variant(&mut self) {
    self.levels.pop();

    if self.depth.is_none() {
      self.retrace();
    }
  }
}
