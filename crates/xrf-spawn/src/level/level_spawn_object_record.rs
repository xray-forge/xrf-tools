use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxImportExport, LtxRead, LtxSectionRead, LtxSectionWrite, LtxWrite};
use xrf_text::UrlBase64;

use crate::constants::NET_ACTION_SPAWN;
use crate::data::alife::alife_object::AlifeObject;
use crate::level::level_spawn_export::LevelSpawnExport;
use crate::level::level_spawn_object::LevelSpawnObject;

/// LTX record of an object in an unpacked level list, a section named by the object's index.
///
/// A typed object uses the keys of a game spawn's ALife object ([`AlifeObject::export`]). An object the typed read
/// refuses has `form = verbatim`: the common fields under the typed keys, the rest of the packet in base64, and the
/// reason. `chunk_id` is written only when it differs from the index.
impl LevelSpawnObject {
  const FORM: &'static str = "form";
  const VERBATIM_FORM: &'static str = "verbatim";
  const REASON: &'static str = "reason";
  const PAYLOAD: &'static str = "payload";
  const CHUNK_ID: &'static str = "chunk_id";

  /// Writes the object's record as section `index` and counts its form in `export`.
  ///
  /// # Errors
  ///
  /// Returns an error when a typed object's fields cannot be written.
  pub(crate) fn export_record(
    &self,
    index: usize,
    ltx: &mut impl LtxWrite,
    export: &mut LevelSpawnExport,
  ) -> XrfResult {
    let section_name: String = index.to_string();

    match self.read_typed_record() {
      Ok(object) => {
        object.export(&section_name, ltx)?;
        export.count_typed();
      }
      Err(reason) => {
        ltx
          .with_section(&section_name)
          .set(Self::FORM, Self::VERBATIM_FORM)
          .set(Self::REASON, &reason)
          .set("section", &self.section)
          .set("name", &self.name)
          .set("script_game_id", self.script_game_id)
          .set("script_rp", self.script_rp)
          .set("position", self.position)
          .set("direction", self.direction)
          .set(Self::PAYLOAD, UrlBase64::encode(&self.payload));
        export.count_verbatim(&reason);
      }
    }

    if usize::try_from(self.id).ok() != Some(index) {
      ltx.with_section(&section_name).set(Self::CHUNK_ID, self.id);
    }

    Ok(())
  }

  /// Reads an object from its record, with the chunk id from `chunk_id` or else from the section's index. A verbatim
  /// record is packed as written, even if the typed read would now accept it.
  ///
  /// # Errors
  ///
  /// Returns an error when a section without `chunk_id` is not named by an index, it names an unknown form, or a field
  /// does not read.
  pub(crate) fn import_record<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx.section(section_name).ok_or_else(|| {
      XrfError::invalid(format!(
        "Level spawn record '{section_name}' should be defined in ltx file"
      ))
    })?;
    let id: u32 = match section.read_optional_field(Self::CHUNK_ID)? {
      Some(id) => id,
      None => section_name.parse().map_err(|_| {
        XrfError::invalid(format!(
          "Level spawn record '{section_name}' is not named by its place in the list, and holds no {}",
          Self::CHUNK_ID
        ))
      })?,
    };

    match section.get(Self::FORM) {
      None => Self::from_alife_object(id, &AlifeObject::import(section_name, ltx)?),
      Some(Self::VERBATIM_FORM) => Ok(Self {
        id,
        net_action: NET_ACTION_SPAWN,
        section: section.read_field("section")?,
        name: section.read_field("name")?,
        script_game_id: section.read_field("script_game_id")?,
        script_rp: section.read_field("script_rp")?,
        position: section.read_field("position")?,
        direction: section.read_field("direction")?,
        payload: UrlBase64::decode(&section.read_field::<String>(Self::PAYLOAD)?)?,
      }),
      Some(form) => Err(XrfError::invalid(format!(
        "Level spawn record '{section_name}' is of form '{form}', expected none for a typed object or '{}'",
        Self::VERBATIM_FORM
      ))),
    }
  }

  /// Returns the typed object when it writes back the same bytes, otherwise the reason to write it verbatim
  /// ([`Self::format_reason`]).
  fn read_typed_record(&self) -> Result<AlifeObject, String> {
    let object: AlifeObject = self
      .read_alife_object()
      .map_err(|error| self.format_reason(&error.to_string()))?;
    let is_written_back: bool = Self::from_alife_object(self.id, &object)
      .and_then(|written| Ok(written.encode_packet()? == self.encode_packet()?))
      .map_err(|error| self.format_reason(&format!("Its typed form does not write back: {error}")))?;

    if !is_written_back {
      return Err(String::from(
        "Its typed form writes back other bytes than it was read from",
      ));
    }

    Ok(object)
  }

  /// Formats a refusal `message` as a record's reason: without the object's name, so that equal reasons group together,
  /// on one line, and with double quotes replaced by single ones. A value with an odd number of double quotes would be
  /// refused on import, since the engine would read the following lines into it.
  fn format_reason(&self, message: &str) -> String {
    message
      .replace(&format!(" '{}'", self.name), "")
      .replace(['\r', '\n'], " ")
      .replace('"', "'")
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_error::XrfResult;
  use xrf_ltx::{LtxRecordWriter, LtxSectionWrite, LtxWrite};
  use xrf_testing::GeneratedResources;

  use crate::fixtures::LevelSpawnObjects;
  use crate::level::level_spawn_file::LevelSpawnFile;
  use crate::level::level_spawn_object::LevelSpawnObject;

  // The reason quotes the packet's text, which can hold an odd number of double quotes.
  #[test]
  fn writes_a_reason_quoting_a_value_as_a_record_that_reads_back() -> XrfResult {
    let object: LevelSpawnObject = LevelSpawnObjects::shadow_of_chernobyl_graph_point(0, "l04u_graph_point_0")?;
    let reason: String = object.format_reason(
      r#"Invalid error: se_test holds game "a\"b" where a spawn holds "nil": simulation state that is not read"#,
    );
    let path: PathBuf = GeneratedResources::create_dir("level_spawn_object_record/quoted_reason")?;
    let mut ltx: LtxRecordWriter = LtxRecordWriter::new();

    object.export_record(0, &mut ltx, &mut Default::default())?;
    ltx.with_section("0").set("reason", &reason);
    ltx.write_to_path(path.join(LevelSpawnFile::UNPACKED_FILE_NAME))?;

    assert_eq!(
      reason,
      "Invalid error: se_test holds game 'a\\'b' where a spawn holds 'nil': simulation state that is not read"
    );
    assert_eq!(
      LevelSpawnFile::import_from_path(&path)?,
      LevelSpawnFile { objects: vec![object] }
    );

    Ok(())
  }

  #[test]
  fn formats_a_reason_without_the_objects_name_on_one_line() -> XrfResult {
    let object: LevelSpawnObject = LevelSpawnObjects::shadow_of_chernobyl_graph_point(0, "esc_wolf")?;

    assert_eq!(
      object.format_reason("Spawn packet 'esc_wolf' state size 1\r\nis less than 'esc_wolf_2'"),
      "Spawn packet state size 1  is less than 'esc_wolf_2'"
    );

    Ok(())
  }
}
