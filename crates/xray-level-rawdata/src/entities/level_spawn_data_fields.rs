use xray_chunk::{ChunkField, ChunkFieldKind, ChunkFieldReplay, ChunkFieldSource};
use xray_editable_level::EditableLevelValue;
use xray_spawn::AlifeObject;
use xrf_error::{XrfError, XrfResult};
use xrf_ini::IniSection;
use xrf_math::Vector3d;

/// Spawn packet of an entity as the Level Editor saves it in `[object_N_spawndata]`.
///
/// Fields are numbered from `000001` (`SIniFileStream::gen_name`) and printed as `CInifile` prints their kind. A
/// [`xray_chunk::ChunkFieldReplay`] reads the packet back from it.
pub struct LevelSpawnDataFields<'a> {
  section: &'a IniSection,
  /// Number of the last field read.
  read: usize,
}

impl<'a> LevelSpawnDataFields<'a> {
  pub const fn new(section: &'a IniSection) -> Self {
    Self { section, read: 0 }
  }

  /// Returns the key of field `number`, printed as `%06d`.
  pub fn format_key(number: usize) -> String {
    format!("{number:06}")
  }

  /// Prints a field's value as the editor does: integers as `%d`, floats as `%f`, vectors as `x, y, z`, and strings
  /// quoted.
  ///
  /// A `u32` past `i32::MAX` prints negative. A `u64` prints in decimal, as `CInifile::w_u64` does outside the editor
  /// build; no GSC scene holds one to compare with.
  pub fn format_value(field: &ChunkField) -> String {
    match field {
      ChunkField::U8(value) => value.to_string(),
      ChunkField::U16(value) => value.to_string(),
      ChunkField::U32(value) => EditableLevelValue::format_u32(*value),
      ChunkField::U64(value) => value.to_string(),
      ChunkField::F32(value) => EditableLevelValue::format_f32(*value),
      ChunkField::Vector3(value) => EditableLevelValue::format_vector3(&Vector3d::from(*value)),
      ChunkField::String(value) => EditableLevelValue::format_quoted(value),
    }
  }

  /// Writes a packet's fields into `section`, numbered from one.
  ///
  /// # Errors
  ///
  /// Returns an error for a string holding a double quote, which `SIniFileStream::w_stringZ` would write unescaped.
  pub fn write_section(fields: &[ChunkField], section: &mut IniSection) -> XrfResult {
    for (index, field) in fields.iter().enumerate() {
      if let ChunkField::String(value) = field
        && value.contains('"')
      {
        return Err(XrfError::invalid(format!(
          "Spawn data string '{value}' holds a double quote, which the editor cannot save"
        )));
      }

      section.set(Self::format_key(index + 1), Self::format_value(field));
    }

    Ok(())
  }

  /// Reads the entity whose spawn packet `data` holds.
  ///
  /// # Errors
  ///
  /// Returns an error when the packet is not of a known class, does not read whole, or is followed by further fields.
  pub fn read_entity(data: &IniSection) -> XrfResult<AlifeObject> {
    let mut fields: LevelSpawnDataFields<'_> = LevelSpawnDataFields::new(data);
    let entity: AlifeObject = AlifeObject::read_spawn_packet(&mut ChunkFieldReplay::new(&mut fields))?;

    fields.ensure_read()?;

    Ok(entity)
  }

  /// Reads the visual the Level Editor draws the spawn point with, its packet's `cse_visual::visual_name`.
  ///
  /// `None` means the class has no visual or the packet names none; the section's config is not consulted.
  ///
  /// # Errors
  ///
  /// Returns an error where [`Self::read_entity`] does.
  pub fn read_visual(data: &IniSection) -> XrfResult<Option<String>> {
    Ok(Self::read_entity(data)?.inherited.get_visual().map(str::to_owned))
  }

  /// Refuses fields past the last one read, which the editor would ignore: they belong to another class's layout.
  ///
  /// # Errors
  ///
  /// Returns an error naming the section and the first field left.
  pub fn ensure_read(&self) -> XrfResult {
    let key: String = Self::format_key(self.read + 1);

    if self.section.get(&key).is_some() {
      return Err(XrfError::invalid(format!(
        "Spawn data [{}] holds field {key} past the packet's last",
        self.section.get_name()
      )));
    }

    Ok(())
  }
}

impl ChunkFieldSource for LevelSpawnDataFields<'_> {
  /// Reads the next field as the editor's `SIniFileStream::r_*` of `kind` does.
  fn read_field(&mut self, kind: ChunkFieldKind) -> XrfResult<ChunkField> {
    let section: &IniSection = self.section;
    let key: String = Self::format_key(self.read + 1);

    self.read += 1;

    Ok(match kind {
      ChunkFieldKind::U8 => ChunkField::U8(section.get_parsed::<u8>(&key)?),
      ChunkFieldKind::U16 => ChunkField::U16(section.get_parsed::<u16>(&key)?),
      ChunkFieldKind::U32 => ChunkField::U32(EditableLevelValue::read_u32(section, &key)?),
      ChunkFieldKind::U64 => ChunkField::U64(section.get_parsed::<u64>(&key)?),
      ChunkFieldKind::F32 => ChunkField::F32(section.get_parsed::<f32>(&key)?),
      ChunkFieldKind::Vector3 => ChunkField::Vector3(EditableLevelValue::read_vector3(section, &key)?.to_array()),
      ChunkFieldKind::String => ChunkField::String(EditableLevelValue::read_quoted(section, &key)?.to_owned()),
    })
  }

  fn is_ended(&self) -> bool {
    self.section.get(&Self::format_key(self.read + 1)).is_none()
  }
}
