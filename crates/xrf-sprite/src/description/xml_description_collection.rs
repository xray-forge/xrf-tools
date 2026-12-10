use std::fs;
use std::path::{Path, PathBuf};

use xrf_collections::OrderedMap;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_vfs::XrayLogicalPath;
use xrf_xml::{XmlDocument, XmlElement, XmlParseOptions};

use crate::description::{
  DescriptionSpriteOptions, TextureFileDescriptor, TextureSpriteDescriptor, XML_ATTRIBUTE_ID, XML_ATTRIBUTE_NAME,
  XML_TAG_FILE, XML_TAG_TEXTURE, XML_TAG_WINDOW,
};
use crate::report::{SpriteListener, SpriteNotice};

/// The sheets a run's descriptions declare, in the order they are first met: files by name, then as each is written.
pub(crate) struct XmlDescriptionCollection {
  /// By the path the engine knows a sheet under, so one spelled two ways is one sheet and not two writing over each
  /// other.
  files: OrderedMap<XrayLogicalPath, TextureFileDescriptor>,
}

impl XmlDescriptionCollection {
  /// Reads the descriptions `options` names, one file or every XML file in a directory, merging sheets described
  /// in several files and handing whatever is passed over to their listener.
  ///
  /// # Errors
  ///
  /// Returns an error when a description cannot be read or names a sheet by no path the engine has, or when one cannot
  /// be parsed in strict mode.
  pub(crate) fn read(options: &DescriptionSpriteOptions) -> XrfResult<Self> {
    let mut collection: Self = Self {
      files: OrderedMap::default(),
    };

    if options.description.is_dir() {
      for path in Self::list_descriptions(&options.description)? {
        collection.read_description(options, &path)?;
      }
    } else {
      collection.read_description(options, &options.description)?;
    }

    Ok(collection)
  }

  /// Every XML file directly in a directory, by name: a file system lists them in an order of its own, and where two
  /// describe one sheet the order decides which sprite is drawn last.
  fn list_descriptions(directory: &Path) -> XrfResult<Vec<PathBuf>> {
    let mut paths: Vec<PathBuf> = Vec::new();

    for entry in fs::read_dir(directory)? {
      let path: PathBuf = entry?.path();

      if XrayExtension::Xml.matches_path(&path) {
        paths.push(path);
      }
    }

    paths.sort_unstable();

    Ok(paths)
  }

  /// Adds the sheets one description file declares.
  fn read_description(&mut self, options: &DescriptionSpriteOptions, path: &Path) -> XrfResult {
    let listener: Option<&SpriteListener> = options.listener.as_ref();
    let contents: Vec<u8> = fs::read(path)?;
    let document: XmlDocument = match XmlDocument::parse_bytes(&contents, XmlParseOptions { allow_dtd: true }) {
      Ok(document) => document,
      Err(error) if options.is_strict => {
        return Err(XrfError::invalid(format!(
          "Failed to parse xml: {} - {}",
          format_path(path),
          error
        )));
      }
      Err(error) => {
        SpriteNotice::DescriptionUnparsable {
          path: path.to_path_buf(),
          reason: error.to_string(),
        }
        .hand_to(listener);

        return Ok(());
      }
    };

    if document.get_root().get_name() != XML_TAG_WINDOW {
      SpriteNotice::DescriptionWithoutWindow {
        path: path.to_path_buf(),
      }
      .hand_to(listener);

      return Ok(());
    }

    for node in document.get_root().children_named(XML_TAG_FILE) {
      let Some(name) = node.find_attribute(XML_ATTRIBUTE_NAME) else {
        SpriteNotice::FileWithoutName.hand_to(listener);

        continue;
      };
      let sprites: Vec<TextureSpriteDescriptor> = Self::read_sprites(node, listener);

      if sprites.is_empty() {
        SpriteNotice::FileWithoutTextures {
          name: String::from(name),
          path: path.to_path_buf(),
        }
        .hand_to(listener);
      } else {
        let path: XrayLogicalPath = XrayLogicalPath::new(name)?;

        self
          .files
          .entry(path)
          .or_insert_with(|| TextureFileDescriptor::new(name))
          .sprites
          .extend(sprites);
      }
    }

    Ok(())
  }

  /// The sprites one `<file>` node declares, whatever its `<texture>` nodes are nested in.
  fn read_sprites(file: &XmlElement, listener: Option<&SpriteListener>) -> Vec<TextureSpriteDescriptor> {
    let mut sprites: Vec<TextureSpriteDescriptor> = Vec::new();

    for node in file.descendants_named(XML_TAG_TEXTURE) {
      match TextureSpriteDescriptor::new_optional_from_node(node) {
        Some(sprite) => sprites.push(sprite),
        None => SpriteNotice::TextureNodeIncomplete {
          id: node.find_attribute(XML_ATTRIBUTE_ID).map(String::from),
          attributes: node
            .get_attributes()
            .map(|(name, value)| (String::from(name), String::from(value)))
            .collect(),
        }
        .hand_to(listener),
      }
    }

    sprites
  }

  /// Narrow the described files down to the ones requested by name, each once and in the order requested.
  ///
  /// A description usually names several sheets, and packing rewrites every one of them. Selecting by
  /// name keeps a change to a single sheet from touching its neighbours. An unknown name is an error
  /// rather than a silently empty run, because that is almost always a typo.
  pub(crate) fn select_files(&self, options: &DescriptionSpriteOptions) -> XrfResult<Vec<&TextureFileDescriptor>> {
    if options.files.is_empty() {
      return Ok(self.files.values().collect());
    }

    let mut selected: OrderedMap<&XrayLogicalPath, &TextureFileDescriptor> = OrderedMap::default();
    let mut unknown: Vec<&str> = Vec::new();

    for name in &options.files {
      // What is no path names no sheet either.
      let requested: Option<XrayLogicalPath> = XrayLogicalPath::new(name).ok();
      let matched: Vec<(&XrayLogicalPath, &TextureFileDescriptor)> = self
        .files
        .iter()
        .filter(|(described, _)| {
          requested
            .as_ref()
            .is_some_and(|requested| Self::is_file_named(described, requested))
        })
        .collect();

      match matched.as_slice() {
        [(described, file)] => {
          selected.insert(described, file);
        }
        [] => unknown.push(name),
        _ => {
          return Err(XrfError::invalid(format!(
            "Expected '{}' to name a single described file, it matches {}",
            name,
            matched
              .iter()
              .map(|(_, file)| file.name.as_str())
              .collect::<Vec<&str>>()
              .join(", ")
          )));
        }
      }
    }

    if !unknown.is_empty() {
      let mut available: Vec<&str> = self.files.values().map(|it| it.name.as_str()).collect();

      available.sort_unstable();

      return Err(XrfError::invalid(format!(
        "Expected requested files to be described in {}, not found: {}, available: {}",
        format_path(&options.description),
        unknown.join(", "),
        available.join(", ")
      )));
    }

    Ok(selected.into_values().collect())
  }

  /// Whether a described file name refers to the requested one.
  ///
  /// Described names carry their directory, as in `ui\ui_actor_weapons`, which is awkward to type on a
  /// command line. The bare file name is accepted too.
  fn is_file_named(described: &XrayLogicalPath, requested: &XrayLogicalPath) -> bool {
    described == requested || described.file_name() == requested.as_str()
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use xrf_dds::ImageFormat;
  use xrf_testing::GeneratedResources;

  use super::XmlDescriptionCollection;
  use crate::description::{DescriptionSpriteOptions, TextureFileDescriptor};
  use crate::report::{SpriteNotice, SpriteNoticeRecorder};

  fn options_for(description: PathBuf) -> DescriptionSpriteOptions {
    DescriptionSpriteOptions {
      listener: None,
      job: Default::default(),
      description,
      base: PathBuf::new(),
      output_path: PathBuf::new(),
      dds_compression_format: ImageFormat::BC3RgbaUnorm,
      files: Vec::new(),
      is_strict: true,
      link_policy: Default::default(),
      is_forced: false,
    }
  }

  #[test]
  fn returns_an_error_for_invalid_xml_in_strict_mode() {
    let path: PathBuf =
      GeneratedResources::write("xml_description/invalid.xml", "<w>").expect("generated description to be written");

    let result = XmlDescriptionCollection::read(&options_for(path.clone()));

    fs::remove_file(&path).unwrap();

    assert!(result.is_err());
  }

  /// A directory of descriptions was selected with a byte-exact `Path::extension` comparison, so a file the author
  /// named `ui_icon_equipment.XML` contributed nothing and the pack produced a sprite sheet missing every icon it
  /// declared, with no error to say why.
  #[test]
  fn reads_a_description_whose_name_was_typed_in_upper_case() {
    let directory: PathBuf = GeneratedResources::write(
      "xml_description/upper-case/UI_ICON_EQUIPMENT.XML",
      "<w><file name=\"ui_icon_equipment\"><texture id=\"wpn_ak74\" x=\"0\" y=\"0\" width=\"4\" height=\"4\">ui_icon_equipment</texture></file></w>",
    )
    .expect("generated description to be written")
    .parent()
    .expect("the description sits in a directory")
    .to_path_buf();

    let collection: XmlDescriptionCollection =
      XmlDescriptionCollection::read(&options_for(directory)).expect("the directory to be read");

    assert_eq!(collection.files.len(), 1, "the upper-case description has to be read");
  }

  #[test]
  fn merges_a_sheet_spelled_two_ways_and_keeps_the_order_of_the_files_naming_them() {
    let directory: PathBuf = GeneratedResources::create_dir("xml_description/merged").expect("description directory");
    let sprite = |id: &str| format!("<texture id=\"{id}\" x=\"0\" y=\"0\" width=\"4\" height=\"4\" />");

    // Written last to first, so an order of creation would not pass for an order by name.
    for (file, sheet, id) in [
      ("c.xml", "ui\\other", "third"),
      ("b.xml", "\\UI/Sheet", "second"),
      ("a.xml", "ui\\sheet", "first"),
    ] {
      fs::write(
        directory.join(file),
        format!("<w><file name=\"{sheet}\">{}</file></w>", sprite(id)),
      )
      .expect("generated description to be written");
    }

    let collection: XmlDescriptionCollection =
      XmlDescriptionCollection::read(&options_for(directory)).expect("the directory to be read");
    let sheets: Vec<(&str, Vec<&str>)> = collection
      .files
      .values()
      .map(|file| {
        (
          file.name.as_str(),
          file.sprites.iter().map(|sprite| sprite.id.as_str()).collect(),
        )
      })
      .collect();

    assert_eq!(
      sheets,
      [("ui\\sheet", vec!["first", "second"]), ("ui\\other", vec!["third"])]
    );
  }

  #[test]
  fn passes_over_a_sprite_whose_place_is_not_a_number() {
    let path: PathBuf = GeneratedResources::write(
      "xml_description/malformed.xml",
      "<w><file name=\"sheet\">\
       <texture id=\"padded\" x=\"0\" y=\"334 \" width=\"4\" height=\"4\" />\
       <texture id=\"word\" x=\"left\" y=\"0\" width=\"4\" height=\"4\" />\
       <texture id=\"empty\" x=\"0\" y=\"0\" width=\"0\" height=\"4\" /></file></w>",
    )
    .expect("generated description to be written");
    let recorder: SpriteNoticeRecorder = SpriteNoticeRecorder::default();
    let collection: XmlDescriptionCollection = XmlDescriptionCollection::read(&DescriptionSpriteOptions {
      listener: recorder.new_listener(),
      ..options_for(path)
    })
    .expect("the description to be read");
    let passed_over: Vec<Option<String>> = recorder
      .list_notices()
      .into_iter()
      .map(|notice| match notice {
        SpriteNotice::TextureNodeIncomplete { id, .. } => id,
        other => panic!("expected only incomplete nodes, got {other:?}"),
      })
      .collect();

    assert_eq!(passed_over, [Some(String::from("word")), Some(String::from("empty"))]);
    let file: &TextureFileDescriptor = collection.files.values().next().expect("the sheet");

    assert_eq!(file.sprites.len(), 1);
    assert_eq!(file.sprites[0].rect.y, 334);
  }
}

#[cfg(test)]
mod select_files_tests {
  use std::path::PathBuf;

  use xrf_collections::OrderedMap;
  use xrf_dds::ImageFormat;
  use xrf_vfs::XrayLogicalPath;

  use super::XmlDescriptionCollection;
  use crate::description::{DescriptionSpriteOptions, TextureFileDescriptor};

  fn collection_of(names: &[&str]) -> XmlDescriptionCollection {
    let mut files: OrderedMap<XrayLogicalPath, TextureFileDescriptor> = OrderedMap::default();

    for name in names {
      let path: XrayLogicalPath = XrayLogicalPath::new(name).expect("a sheet path");

      files.insert(path, TextureFileDescriptor::new(name));
    }

    XmlDescriptionCollection { files }
  }

  fn options_for(files: &[&str]) -> DescriptionSpriteOptions {
    DescriptionSpriteOptions {
      listener: None,
      job: Default::default(),
      description: PathBuf::from("ui_actor_upgrades.xml"),
      base: PathBuf::new(),
      output_path: PathBuf::new(),
      dds_compression_format: ImageFormat::BC3RgbaUnorm,
      files: files.iter().map(|it| String::from(*it)).collect(),
      is_strict: false,
      link_policy: Default::default(),
      is_forced: false,
    }
  }

  #[test]
  fn selects_every_file_when_none_requested() {
    let collection: XmlDescriptionCollection = collection_of(&[r"ui\ui_actor_weapons", r"ui\ui_actor_armor"]);

    assert_eq!(
      collection
        .select_files(&options_for(&[]))
        .expect("expect all files to be selected")
        .len(),
      2
    );
  }

  #[test]
  fn selects_by_bare_file_name() {
    let collection: XmlDescriptionCollection = collection_of(&[r"ui\ui_actor_weapons", r"ui\ui_actor_armor"]);

    let selected = collection
      .select_files(&options_for(&["ui_actor_weapons"]))
      .expect("expect the bare name to resolve");

    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].name, r"ui\ui_actor_weapons");
  }

  #[test]
  fn selects_by_full_name_with_either_separator() {
    let collection: XmlDescriptionCollection = collection_of(&[r"ui\ui_actor_weapons"]);

    for requested in [r"ui\ui_actor_weapons", "ui/ui_actor_weapons"] {
      assert_eq!(
        collection
          .select_files(&options_for(&[requested]))
          .expect("expect either separator to resolve")
          .len(),
        1,
        "Expect {requested} to resolve"
      );
    }
  }

  #[test]
  fn selects_a_file_asked_for_twice_once() {
    let collection: XmlDescriptionCollection = collection_of(&[r"ui\ui_actor_weapons"]);

    assert_eq!(
      collection
        .select_files(&options_for(&["ui_actor_weapons", "ui/UI_Actor_Weapons"]))
        .expect("expect both spellings to resolve")
        .len(),
      1,
      "Expect one sheet not to be worked on by two workers at once"
    );
  }

  #[test]
  fn rejects_an_unknown_name() {
    let collection: XmlDescriptionCollection = collection_of(&[r"ui\ui_actor_weapons"]);

    assert!(
      collection.select_files(&options_for(&["ui_typo"])).is_err(),
      "Expect an unknown name to fail rather than pack nothing"
    );
  }

  #[test]
  fn rejects_an_ambiguous_bare_name() {
    let collection: XmlDescriptionCollection = collection_of(&[r"ui\ui_actor_weapons", r"hud\ui_actor_weapons"]);

    assert!(
      collection.select_files(&options_for(&["ui_actor_weapons"])).is_err(),
      "Expect a bare name matching two described files to fail"
    );
  }
}
