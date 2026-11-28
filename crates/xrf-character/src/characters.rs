use std::collections::HashMap;

use xrf_collections::OrderedMap;
use xrf_collections::indexmap::map::Entry;
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XraySearch;
use xrf_xml::{XmlElementSpan, XmlEngineSource, XmlSourceDocument};

use crate::character_file_kind::CharacterFileKind;
use crate::character_finding::CharacterFinding;
use crate::character_finding_kind::CharacterFindingKind;
use crate::character_listed_files::CharacterListedFiles;
use crate::character_profile::CharacterProfile;
use crate::specific_character::SpecificCharacter;

/// The specific characters and profiles a game tree declares, each kept by id in the order its file was read.
///
/// Built by reading character files into it, each read answering what it found wrong; a file that does not read
/// declares nothing and the rest still read.
#[derive(Debug, Default)]
pub struct Characters {
  characters: OrderedMap<String, SpecificCharacter>,
  profiles: OrderedMap<String, CharacterProfile>,
}

impl Characters {
  /// Read exactly the files `system.ltx` lists under a prefix, characters then profiles, each in list order, as the
  /// engine's id index does.
  ///
  /// A listed file the tree does not hold, or one that does not read, becomes a finding.
  pub fn read_listed(
    &mut self,
    search: &XraySearch,
    prefix: &str,
    files: &CharacterListedFiles,
  ) -> Vec<CharacterFinding> {
    let mut findings: Vec<CharacterFinding> = Vec::new();
    // Anomaly's characters each include one of a few shared parts, so a part is read from the tree once, not once for
    // every character naming it.
    let mut parts: HashMap<String, Vec<u8>> = HashMap::new();
    let mut read_include = |path: &str| -> XrfResult<Vec<u8>> {
      if let Some(part) = parts.get(path) {
        return Ok(part.clone());
      }

      let part: Vec<u8> = search.read(path)?;

      parts.insert(path.to_owned(), part.clone());

      Ok(part)
    };

    for (names, kind) in [
      (&files.characters, CharacterFileKind::Characters),
      (&files.profiles, CharacterFileKind::Profiles),
    ] {
      for name in names {
        let logical_path: String = CharacterListedFiles::resolve_logical_path(prefix, name);

        if matches!(search.find(&logical_path), Ok(None)) {
          findings.push(CharacterFinding {
            kind: CharacterFindingKind::Missing,
            logical_path,
            message: format!("'{name}' is listed in system.ltx, but the tree holds no such file"),
          });

          continue;
        }

        findings.extend(match search.read(&logical_path) {
          Ok(source) => self.read_bytes(&logical_path, &source, kind, &mut read_include),
          Err(error) => vec![Self::find_unreadable(&logical_path, &error)],
        });
      }
    }

    findings
  }

  /// Read one character file of a kind with its includes spliced in, `#include` lines resolved against the search, and
  /// answer what it found wrong: the file not reading, or ids declared again.
  pub fn read_file(
    &mut self,
    search: &XraySearch,
    logical_path: &str,
    kind: CharacterFileKind,
  ) -> Vec<CharacterFinding> {
    match search.read(logical_path) {
      Ok(source) => self.read_bytes(logical_path, &source, kind, &mut |path| search.read(path)),
      Err(error) => vec![Self::find_unreadable(logical_path, &error)],
    }
  }

  /// The finding a file that does not open or parse becomes.
  fn find_unreadable(logical_path: &str, error: &XrfError) -> CharacterFinding {
    CharacterFinding {
      kind: CharacterFindingKind::Unreadable,
      logical_path: logical_path.to_owned(),
      message: error.to_string(),
    }
  }

  /// Read one character file of a kind from its bytes, as `read_file` does once it has them, each `#include` read by
  /// `read_include` from its logical path; `logical_path` names the file in what it declares and in findings.
  pub fn read_bytes(
    &mut self,
    logical_path: &str,
    source: &[u8],
    kind: CharacterFileKind,
    read_include: &mut dyn FnMut(&str) -> XrfResult<Vec<u8>>,
  ) -> Vec<CharacterFinding> {
    let document: XrfResult<XmlSourceDocument> = XmlEngineSource::parse(source, read_include);

    match document {
      Ok(document) => self.read_root(document.root(), logical_path, kind),
      Err(error) => vec![Self::find_unreadable(logical_path, &error)],
    }
  }

  fn read_root(&mut self, root: &XmlElementSpan, logical_path: &str, kind: CharacterFileKind) -> Vec<CharacterFinding> {
    match kind {
      CharacterFileKind::Characters => root
        .children_named(SpecificCharacter::ELEMENT)
        .filter_map(|element| SpecificCharacter::read(element, logical_path))
        .filter_map(|character| {
          Self::insert(
            &mut self.characters,
            "Character",
            character.get_id().to_owned(),
            character,
            logical_path,
          )
        })
        .collect(),
      CharacterFileKind::Profiles => root
        .children_named(CharacterProfile::ELEMENT)
        .filter_map(|element| CharacterProfile::read(element, logical_path))
        .filter_map(|profile| {
          Self::insert(
            &mut self.profiles,
            "Profile",
            profile.get_id().to_owned(),
            profile,
            logical_path,
          )
        })
        .collect(),
    }
  }

  /// Keep the first declaration of an id, as the engine's id index does, and answer a finding for any other.
  fn insert<T>(
    map: &mut OrderedMap<String, T>,
    label: &str,
    id: String,
    value: T,
    logical_path: &str,
  ) -> Option<CharacterFinding> {
    match map.entry(id) {
      Entry::Vacant(entry) => {
        entry.insert(value);

        None
      }
      Entry::Occupied(entry) => Some(CharacterFinding {
        kind: CharacterFindingKind::Duplicate,
        logical_path: logical_path.to_owned(),
        message: format!(
          "{label} '{}' is declared again, and the first declaration is the one the engine reads",
          entry.key()
        ),
      }),
    }
  }

  /// Specific characters by id, in the order their files were read, which is the engine's character index order.
  pub fn get_characters(&self) -> &OrderedMap<String, SpecificCharacter> {
    &self.characters
  }

  /// Profiles by id, in the order their files were read.
  pub fn get_profiles(&self) -> &OrderedMap<String, CharacterProfile> {
    &self.profiles
  }

  /// The specific character declared with an id, the first declaration where there are several.
  pub fn find_character(&self, id: &str) -> Option<&SpecificCharacter> {
    self.characters.get(id)
  }

  /// The profile declared with an id, the first declaration where there are several.
  pub fn find_profile(&self, id: &str) -> Option<&CharacterProfile> {
    self.profiles.get(id)
  }

  /// The characters an NPC of a profile can be: the pinned one, or every character the profile may pick by class.
  ///
  /// The engine picks one of the candidates at spawn and narrows them by rank, reputation and the characters already in
  /// use first when it can, so this answers every character the NPC may be.
  pub fn resolve_profile(&self, profile: &CharacterProfile) -> Vec<&SpecificCharacter> {
    if let Some(id) = profile.get_specific_character() {
      return self.characters.get(id).into_iter().collect();
    }

    self
      .characters
      .values()
      .filter(|character| character.is_random())
      .filter(|character| {
        profile
          .get_class()
          .is_none_or(|class| character.get_class() == Some(class))
      })
      .collect()
  }

  /// Whether an NPC of a profile can be spawned at all, as `CSE_ALifeTraderAbstract::specific_character` decides.
  ///
  /// A pinned character has to be declared. A profile picking by class falls back to a `team_default` character of the
  /// class when rank, reputation and characters already in use rule the others out, and the engine asserts on a class
  /// without one, so at least one has to be there whether or not the fallback is ever taken.
  pub fn is_profile_resolvable(&self, profile: &CharacterProfile) -> bool {
    if profile.get_specific_character().is_some() {
      return !self.resolve_profile(profile).is_empty();
    }

    self
      .resolve_profile(profile)
      .iter()
      .any(|character| character.is_team_default())
  }
}
