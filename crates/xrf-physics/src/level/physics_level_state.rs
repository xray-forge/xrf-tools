use std::sync::Arc;

use oxijolt::Shape;
use xray_gamemtl::GameMtlFile;
use xrf_error::{XrfError, XrfResult};
use xrf_hash::ContentKey;
use xrf_math::{Aabb, Vector3d};

use crate::level::face_kind::FaceKind;
use crate::level::physics_level::PhysicsLevel;

impl PhysicsLevel {
  /// Magic at the start of every saved state.
  const STATE_MAGIC: [u8; 8] = *b"XRFPHYS\0";
  /// Revision of the way this crate builds a level from its form and materials. Raise it with every change to what a
  /// built level holds, such as the winding, the face kinds or the mesh settings; otherwise older states are still
  /// restored.
  const STATE_REVISION: u32 = 3;

  /// Returns the fingerprint of the level built from the collision form keyed `form` with `materials`. `form` is the
  /// `ContentKey` of the form as read (`LevelCformGeometry::hash_content`).
  ///
  /// It covers the build's revision, the face kind of each material and the form. A saved state is restored only under
  /// the fingerprint it was saved with. The engine's build is not part of it: each shape's own header holds that, so a
  /// state from another build is refused, and the level built again is saved under the same fingerprint.
  pub fn fingerprint(form: &[u8; 16], materials: &GameMtlFile) -> [u8; 16] {
    let kinds: Vec<u8> = Self::find_kinds(materials)
      .iter()
      .map(|kind| match kind {
        FaceKind::Solid => 0,
        FaceKind::Passed => 1,
        FaceKind::Injurious => 2,
      })
      .collect();

    ContentKey::of(
      &[
        ContentKey::of(&Self::STATE_REVISION.to_le_bytes()),
        ContentKey::of(&kinds),
        *form,
      ]
      .concat(),
    )
  }

  /// Saves the level as bytes for [`Self::restore_state`], under `fingerprint` ([`Self::fingerprint`]): its counts, its
  /// bounds and each shape in the engine's format.
  ///
  /// # Errors
  ///
  /// Returns an error when the engine cannot save a shape.
  pub fn save_state(&self, fingerprint: &[u8; 16]) -> XrfResult<Vec<u8>> {
    let shapes: Vec<Vec<u8>> = [
      Some(&*self.shape),
      self.passable_shape.as_ref(),
      self.injurious_shape.as_ref(),
    ]
    .into_iter()
    .map(|shape| shape.map_or(Ok(Vec::new()), Shape::save_binary_state))
    .collect::<Result<Vec<Vec<u8>>, _>>()
    .map_err(|error| XrfError::internal(format!("the level's collision does not save: {error}")))?;
    let mut bytes: Vec<u8> = Vec::with_capacity(128 + shapes.iter().map(Vec::len).sum::<usize>());

    bytes.extend_from_slice(&Self::STATE_MAGIC);
    bytes.extend_from_slice(&Self::STATE_REVISION.to_le_bytes());
    bytes.extend_from_slice(fingerprint);
    bytes.extend_from_slice(&(self.passable as u64).to_le_bytes());
    bytes.extend_from_slice(&(self.dropped as u64).to_le_bytes());

    for value in [self.bounds.min, self.bounds.max]
      .iter()
      .flat_map(|corner| [corner.x, corner.y, corner.z])
    {
      bytes.extend_from_slice(&value.to_le_bytes());
    }

    for shape in &shapes {
      bytes.extend_from_slice(&(shape.len() as u64).to_le_bytes());
      bytes.extend_from_slice(shape);
    }

    Ok(bytes)
  }

  /// Restores the level [`Self::save_state`] saved as `bytes` under `fingerprint`. It takes a few milliseconds, where
  /// building a large level takes several hundred on 12 cores.
  ///
  /// The bytes are checked before the engine reads them: the magic, the revision and the fingerprint here, then each
  /// shape's header and checksum, which refuse another build of the engine, truncated bytes and damage.
  ///
  /// # Errors
  ///
  /// Returns an error for bytes of another revision, fingerprint or engine build, and for truncated or damaged bytes;
  /// the level must then be built from its form.
  ///
  /// # Safety
  ///
  /// `bytes` must be what `save_state` wrote, or an accidentally truncated, damaged or outdated copy of it, which the
  /// checks refuse. The engine does not validate the inside of its own records, so bytes crafted to pass the checks
  /// could make it read and write out of bounds. Never restore bytes whose writer is not trusted as the game itself is.
  #[expect(
    unsafe_code,
    reason = "the engine restores its saved shapes only through an unsafe call"
  )]
  pub unsafe fn restore_state(bytes: &[u8], fingerprint: &[u8; 16]) -> XrfResult<Self> {
    let mut reader: StateReader<'_> = StateReader { rest: bytes };

    if reader.take(Self::STATE_MAGIC.len())? != Self::STATE_MAGIC {
      return Err(StateReader::invalid("is not one"));
    }

    if reader.take(4)? != Self::STATE_REVISION.to_le_bytes() {
      return Err(StateReader::invalid("is of another revision"));
    }

    if reader.take(fingerprint.len())? != fingerprint {
      return Err(StateReader::invalid("is of another form or other materials"));
    }

    let passable: usize = reader.read_count()?;
    let dropped: usize = reader.read_count()?;
    let [min_x, min_y, min_z, max_x, max_y, max_z]: [f32; 6] = [
      reader.read_f32()?,
      reader.read_f32()?,
      reader.read_f32()?,
      reader.read_f32()?,
      reader.read_f32()?,
      reader.read_f32()?,
    ];
    let mut shapes: [Option<Shape>; 3] = [None, None, None];

    for shape in &mut shapes {
      let length: usize = reader.read_count()?;
      let saved: &[u8] = reader.take(length)?;

      if !saved.is_empty() {
        // SAFETY: the caller guarantees that `bytes` came from `save_state`; the engine's checks refuse accidental
        // damage to them before reading the records.
        let restored: Shape = unsafe { Shape::restore_binary_state(saved) }
          .map_err(|error| XrfError::invalid(format!("the saved collision does not restore: {error}")))?;

        *shape = Some(restored);
      }
    }

    if !reader.rest.is_empty() {
      return Err(StateReader::invalid("has bytes past its end"));
    }

    let [shape, passable_shape, injurious_shape] = shapes;

    Ok(Self {
      shape: Arc::new(shape.ok_or_else(|| StateReader::invalid("has no solid collision"))?),
      passable_shape,
      injurious_shape,
      passable,
      dropped,
      bounds: Aabb {
        min: Vector3d::new(min_x, min_y, min_z),
        max: Vector3d::new(max_x, max_y, max_z),
      },
    })
  }
}

/// Reader of a saved state from its start, which refuses a read past the end.
struct StateReader<'a> {
  rest: &'a [u8],
}

impl<'a> StateReader<'a> {
  /// Takes the next `length` bytes.
  fn take(&mut self, length: usize) -> XrfResult<&'a [u8]> {
    let (taken, rest) = self
      .rest
      .split_at_checked(length)
      .ok_or_else(|| Self::invalid("is truncated"))?;

    self.rest = rest;

    Ok(taken)
  }

  /// Reads the next count, a little-endian `u64`.
  fn read_count(&mut self) -> XrfResult<usize> {
    let word: [u8; 8] = self.take(8)?.try_into().map_err(|_| Self::invalid("is truncated"))?;

    usize::try_from(u64::from_le_bytes(word)).map_err(|_| Self::invalid("holds a count past this machine's range"))
  }

  /// Reads the next little-endian `f32`.
  fn read_f32(&mut self) -> XrfResult<f32> {
    let word: [u8; 4] = self.take(4)?.try_into().map_err(|_| Self::invalid("is truncated"))?;

    Ok(f32::from_le_bytes(word))
  }

  fn invalid(what: &str) -> XrfError {
    XrfError::invalid(format!("the saved collision {what}"))
  }
}
