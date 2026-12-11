use std::fs::File;
use std::io::Write;
use std::path::Path;

use xrf_chunk::{
  ChunkDataSource, ChunkLayout, ChunkReadWrite, ChunkReader, ChunkSequence, ChunkWriter, FormatWidth, XrayBytes,
  XrayWrite,
};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};

use crate::bone::editable_bone::EditableBone;
use crate::editable_chunks::EditableChunks;
use crate::mesh::editable_mesh::EditableMesh;
use crate::motion::editable_motion::EditableMotion;
use crate::object::editable_actor_transform::EditableActorTransform;
use crate::object::editable_bone_part::EditableBonePart;
use crate::object::editable_description::EditableDescription;
use crate::object::editable_occluder::EditableOccluder;
use crate::object::editable_surface::EditableSurface;

/// An editable object, the `.object` file the SDK's Actor and Level editors open and an OGF is exported from. It holds
/// what the export drops: shared points, vertex maps, smoothing groups and every surface's names.
///
/// Every chunk the SDK names is a field. The body's, each mesh's and each bone's [`ChunkLayout`] keep the stored order
/// and any chunk no field takes, so a file writes back byte for byte whichever tool saved it, and an object built in
/// code is written in `CEditableObject::Save`'s order.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableObjectFile {
  /// `CEditableObject::m_objectFlags`: dynamic, HOM, multiple usage, sound occluder and the rest.
  pub flags: u32,
  /// Bytes the flags chunk holds: 4 as the editor writes it, 1 in an older object. `CEditableObject::Load` copies
  /// however many there are into the low bytes.
  pub flags_size: u8,
  /// The script class the Level Editor gives the object, `None` where the chunk is absent.
  pub class_script: Option<String>,
  /// The LOD reference, `None` where the chunk is absent.
  pub lods: Option<String>,
  /// `None` where the object stores no mesh list at all.
  pub meshes: Option<Vec<EditableMesh>>,
  // todo: Read the older `EOBJ_CHUNK_SURFACES` and `_SURFACES2` layouts the SDK still loads, which stay extra chunks.
  pub surfaces: Option<Vec<EditableSurface>>,
  pub bones: Option<Vec<EditableBone>>,
  /// Skeleton motions stored in the object itself, `EOBJ_CHUNK_SMOTIONS`, kept as stored bytes so an older layout
  /// writes back as it was; [`Self::get_embedded_motions`] reads them.
  pub embedded_motions: Option<Vec<u8>>,
  /// The `.skls` motion files the object plays, by path.
  pub motion_references: Option<Vec<String>>,
  pub bone_parts: Option<Vec<EditableBonePart>>,
  pub actor_transform: Option<EditableActorTransform>,
  pub description: Option<EditableDescription>,
  /// How the body's chunks were laid out in its file.
  pub layout: ChunkLayout,
}

impl EditableObjectFile {
  /// `EOBJ_CURRENT_VERSION`, the only version `CEditableObject::Load` accepts.
  pub const VERSION: u16 = 0x0010;

  /// `EOBJ_CHUNK_OBJECT_BODY`, the one chunk at the root of the file that holds every other.
  pub const BODY_CHUNK_ID: u32 = 0x7777;

  pub const VERSION_CHUNK_ID: u32 = 0x0900;
  pub const FLAGS_CHUNK_ID: u32 = 0x0903;
  pub const SURFACES_CHUNK_ID: u32 = 0x0907;
  pub const MESHES_CHUNK_ID: u32 = 0x0910;
  pub const CLASS_SCRIPT_CHUNK_ID: u32 = 0x0912;
  pub const EMBEDDED_MOTIONS_CHUNK_ID: u32 = 0x0916;
  pub const ACTOR_TRANSFORM_CHUNK_ID: u32 = 0x0920;
  pub const BONES_CHUNK_ID: u32 = 0x0921;
  pub const DESCRIPTION_CHUNK_ID: u32 = 0x0922;
  pub const BONE_PARTS_CHUNK_ID: u32 = 0x0923;
  pub const LODS_CHUNK_ID: u32 = 0x0925;
  pub const MOTION_REFERENCES_CHUNK_ID: u32 = 0x0926;

  /// `CEditableObject::eoDynamic`: the object is a skinned or animated model rather than level geometry.
  pub const DYNAMIC_FLAG: u32 = 1 << 0;

  /// `CEditableObject::eoProgressive`: the export builds sliding-window detail levels of the mesh.
  pub const PROGRESSIVE_FLAG: u32 = 1 << 1;

  /// `CEditableObject::eoUsingLOD`: a multi-use object drawn far off as the impostor its LOD textures give.
  pub const USING_LOD_FLAG: u32 = 1 << 2;

  /// `CEditableObject::eoHOM`: the object is an occluder the Build writes to `level.hom`, not level geometry.
  pub const HOM_FLAG: u32 = 1 << 3;

  /// `CEditableObject::eoMultipleUsage`: the object is a model placed many times, built once with each placement
  /// referencing it.
  pub const MULTIPLE_USAGE_FLAG: u32 = 1 << 4;

  /// `CEditableObject::eoSoundOccluder`: the object is a sound occluder the Build writes to `level.som`.
  pub const SOUND_OCCLUDER_FLAG: u32 = 1 << 5;

  /// Bytes the flags chunk holds as the current editor writes it.
  pub const FLAGS_SIZE: u8 = 4;

  /// The skeleton motions the object stores itself, none where it stores no chunk of them.
  ///
  /// # Errors
  ///
  /// Returns an error where the stored motions are not ones [`EditableMotion::read_list`] reads.
  pub fn get_embedded_motions(&self) -> XrfResult<Vec<EditableMotion>> {
    self
      .embedded_motions
      .as_deref()
      .map_or_else(|| Ok(Vec::new()), EditableMotion::read_list)
  }

  /// Reads an editable object from a path.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be opened, or is not an editable object [`Self::read_from_chunk`] reads.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_file(File::open(path).map_err(|error| {
      XrfError::not_found(format!(
        "Editable object was not read: {}, error: {error}",
        format_path(path.as_ref())
      ))
    })?)
  }

  /// Reads an editable object from an open file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or is not an editable object [`Self::read_from_chunk`] reads.
  pub fn read_from_file(file: File) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_file(file)?)
  }

  /// Reads an editable object from bytes already in hand.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not an editable object [`Self::read_from_chunk`] reads.
  pub fn read_from_bytes(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_chunk(&mut ChunkReader::from_vec(bytes)?)
  }

  /// Reads the file's root, which must hold the body chunk alone: the SDK reads nothing else, so anything beside it
  /// would be lost on write.
  ///
  /// # Errors
  ///
  /// Returns an error when the root holds anything but one body chunk, or the body is not one
  /// [`Self::read_from_body_chunk`] reads.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let mut chunks: Vec<ChunkReader<D>> = reader.read_children()?;

    match chunks.as_mut_slice() {
      [body] if body.id == Self::BODY_CHUNK_ID => Self::read_from_body_chunk::<D>(body),
      _ => Err(XrfError::invalid(format!(
        "Editable object root holds chunks {:?}, expected the body chunk {} alone",
        chunks.iter().map(|chunk| chunk.id).collect::<Vec<u32>>(),
        Self::BODY_CHUNK_ID
      ))),
    }
  }

  /// Reads the body chunk's children, as `CEditableObject::Load` finds them.
  ///
  /// # Errors
  ///
  /// Returns an error on a version other than [`Self::VERSION`], no flags chunk, a chunk holding more or less than its
  /// fields, a mesh or bone list not numbered from zero, a count running past its chunk, or a mesh or bone that fails
  /// to read.
  pub fn read_from_body_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let mut version: Option<u16> = None;
    let mut flags: Option<u32> = None;
    let mut flags_size: u8 = Self::FLAGS_SIZE;
    let mut class_script: Option<String> = None;
    let mut lods: Option<String> = None;
    let mut meshes: Option<Vec<EditableMesh>> = None;
    let mut surfaces: Option<Vec<EditableSurface>> = None;
    let mut bones: Option<Vec<EditableBone>> = None;
    let mut embedded_motions: Option<Vec<u8>> = None;
    let mut motion_references: Option<Vec<String>> = None;
    let mut bone_parts: Option<Vec<EditableBonePart>> = None;
    let mut actor_transform: Option<EditableActorTransform> = None;
    let mut description: Option<EditableDescription> = None;

    let layout: ChunkLayout = ChunkLayout::read(reader, |chunk| {
      match chunk.id {
        Self::VERSION_CHUNK_ID if version.is_none() => version = Some(chunk.read_u16_payload()?),
        Self::FLAGS_CHUNK_ID if flags.is_none() => {
          flags_size = Self::check_flags_size(chunk.read_bytes_remain())?;
          flags = Some(
            u32::try_from(XrayBytes::read_uint(&chunk.read_remaining()?, flags_size.into()))
              .map_err(|_| XrfError::invalid("Object flags do not fit 32 bits"))?,
          );
        }
        Self::CLASS_SCRIPT_CHUNK_ID if class_script.is_none() => {
          class_script = Some(chunk.read_w1251_string_payload()?);
        }
        Self::LODS_CHUNK_ID if lods.is_none() => lods = Some(chunk.read_w1251_string_payload()?),
        Self::MESHES_CHUNK_ID if meshes.is_none() => {
          meshes = Some(chunk.read_numbered_children("mesh", |chunk| EditableMesh::read::<D>(chunk))?);
        }
        Self::SURFACES_CHUNK_ID if surfaces.is_none() => {
          surfaces = Some(EditableChunks::read_whole(chunk, "surfaces", |chunk| {
            EditableChunks::read_counted::<D, _>(chunk, EditableSurface::MIN_SERIALIZED_SIZE, "surfaces", |chunk| {
              chunk.read_xr()
            })
          })?);
        }
        Self::BONES_CHUNK_ID if bones.is_none() => {
          bones = Some(chunk.read_numbered_children("bone", |chunk| EditableBone::read::<D>(chunk))?);
        }
        Self::EMBEDDED_MOTIONS_CHUNK_ID if embedded_motions.is_none() => {
          embedded_motions = Some(chunk.read_remaining()?);
        }
        Self::MOTION_REFERENCES_CHUNK_ID if motion_references.is_none() => {
          motion_references = Some(EditableChunks::read_whole(chunk, "motion references", |chunk| {
            EditableChunks::read_counted::<D, _>(chunk, 1, "motion references", |chunk| chunk.read_w1251_string())
          })?);
        }
        Self::BONE_PARTS_CHUNK_ID if bone_parts.is_none() => {
          bone_parts = Some(EditableChunks::read_whole(chunk, "bone parts", |chunk| {
            EditableChunks::read_counted::<D, _>(chunk, EditableBonePart::MIN_SERIALIZED_SIZE, "bone parts", |chunk| {
              chunk.read_xr()
            })
          })?);
        }
        Self::ACTOR_TRANSFORM_CHUNK_ID if actor_transform.is_none() => {
          actor_transform = Some(EditableChunks::read_whole(chunk, "actor transform", |chunk| {
            chunk.read_xr()
          })?);
        }
        Self::DESCRIPTION_CHUNK_ID if description.is_none() => {
          description = Some(EditableChunks::read_whole(chunk, "description", |chunk| {
            chunk.read_xr()
          })?);
        }
        _ => return Ok(false),
      }

      Ok(true)
    })?;

    EditableChunks::require_version(
      EditableChunks::require(version, "object version")?,
      Self::VERSION,
      "object",
    )?;

    Ok(Self {
      flags: EditableChunks::require(flags, "object flags")?,
      flags_size,
      class_script,
      lods,
      meshes,
      surfaces,
      bones,
      embedded_motions,
      motion_references,
      bone_parts,
      actor_transform,
      description,
      layout,
    })
  }

  /// Writes the object to a path, creating the directories leading to it.
  ///
  /// # Errors
  ///
  /// Returns an error when the object cannot be written as [`Self::write_to_bytes`] says, or the file cannot be.
  pub fn write_to_path<P: AsRef<Path>>(&self, path: &P) -> XrfResult {
    Ok(StagedFile::write_creating_directories(
      path.as_ref(),
      &self.write_to_bytes()?,
    )?)
  }

  /// The object as the bytes of a file: the body chunk alone, as `CEditableObject::Save` frames it.
  ///
  /// # Errors
  ///
  /// Returns an error when a list is longer than its count holds, a mesh's lists disagree, or a string cannot be
  /// encoded.
  pub fn write_to_bytes(&self) -> XrfResult<Vec<u8>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    self.write_body(&mut writer)?;

    writer.flush_chunk_into_buffer(Self::BODY_CHUNK_ID)
  }

  /// Writes the body's children as [`Self::layout`] lays them out, and any it does not list in the order
  /// `CEditableObject::Save` writes them.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::write_to_bytes`] does.
  pub fn write_body(&self, writer: &mut ChunkWriter) -> XrfResult {
    let mut sequence: ChunkSequence = ChunkSequence::new();

    sequence.push(Self::VERSION_CHUNK_ID, |writer| Ok(writer.write_u16(Self::VERSION)?))?;

    if let Some(class_script) = &self.class_script {
      sequence.push(Self::CLASS_SCRIPT_CHUNK_ID, |writer| {
        writer.write_w1251_string(class_script)?;

        Ok(())
      })?;
    }

    if let Some(lods) = &self.lods {
      sequence.push(Self::LODS_CHUNK_ID, |writer| {
        writer.write_w1251_string(lods)?;

        Ok(())
      })?;
    }

    sequence.push(Self::FLAGS_CHUNK_ID, |writer| {
      let size: usize = Self::check_flags_size(self.flags_size.into())?.into();

      if size < 4 && self.flags >> (size * 8) != 0 {
        return Err(XrfError::invalid(format!(
          "Object flags {:#x} do not fit the {size} bytes the flags chunk holds",
          self.flags
        )));
      }

      let mut bytes: [u8; 4] = [0; 4];

      XrayBytes::write_uint(&mut bytes, self.flags.into(), size);

      Ok(writer.write_all(&bytes[..size])?)
    })?;

    if let Some(meshes) = &self.meshes {
      sequence.push(Self::MESHES_CHUNK_ID, |writer| {
        EditableChunks::write_numbered(writer, meshes, |mesh, writer| mesh.write(writer))
      })?;
    }

    if let Some(surfaces) = &self.surfaces {
      sequence.push(Self::SURFACES_CHUNK_ID, |writer| {
        EditableChunks::write_counted(writer, surfaces, "Surfaces")
      })?;
    }

    if let Some(bones) = &self.bones {
      sequence.push(Self::BONES_CHUNK_ID, |writer| {
        EditableChunks::write_numbered(writer, bones, |bone, writer| bone.write(writer))
      })?;
    }

    if let Some(motions) = &self.embedded_motions {
      sequence.push(Self::EMBEDDED_MOTIONS_CHUNK_ID, |writer| Ok(writer.write_all(motions)?))?;
    }

    if let Some(references) = &self.motion_references {
      sequence.push(Self::MOTION_REFERENCES_CHUNK_ID, |writer| {
        writer.write_u32(u32::narrow(references.len(), "Motion references")?)?;

        for reference in references {
          writer.write_w1251_string(reference)?;
        }

        Ok(())
      })?;
    }

    if let Some(parts) = &self.bone_parts {
      sequence.push(Self::BONE_PARTS_CHUNK_ID, |writer| {
        EditableChunks::write_counted(writer, parts, "Bone parts")
      })?;
    }

    if let Some(transform) = &self.actor_transform {
      sequence.push(Self::ACTOR_TRANSFORM_CHUNK_ID, |writer| transform.write(writer))?;
    }

    if let Some(description) = &self.description {
      sequence.push(Self::DESCRIPTION_CHUNK_ID, |writer| description.write(writer))?;
    }

    self.layout.write(writer, sequence)
  }

  /// Whether the object is a dynamic model the Actor Editor exports to its own OGF, rather than level geometry.
  pub const fn is_dynamic(&self) -> bool {
    self.flags & Self::DYNAMIC_FLAG != 0
  }

  /// Whether the object's export builds the coarser levels it is drawn from at a distance.
  pub const fn is_progressive(&self) -> bool {
    self.flags & Self::PROGRESSIVE_FLAG != 0
  }

  /// What the object occludes, sight before sound where it is flagged both, as the Level Editor reads the flags; `None`
  /// for an object not flagged an occluder.
  pub const fn get_occluder(&self) -> Option<EditableOccluder> {
    if self.flags & Self::HOM_FLAG != 0 {
      Some(EditableOccluder::Hom)
    } else if self.flags & Self::SOUND_OCCLUDER_FLAG != 0 {
      Some(EditableOccluder::Sound)
    } else {
      None
    }
  }

  /// Refuses a flags chunk `r_chunk` could not read into the flags: empty, or wider than them.
  fn check_flags_size(size: u64) -> XrfResult<u8> {
    match u8::try_from(size) {
      Ok(size @ 1..=Self::FLAGS_SIZE) => Ok(size),
      _ => Err(XrfError::invalid(format!(
        "Unexpected object flags chunk of {size} bytes, the editor reads 1 to {}",
        Self::FLAGS_SIZE
      ))),
    }
  }
}
