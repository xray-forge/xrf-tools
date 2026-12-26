use serde::Serialize;
use xrf_collections::indexmap::map::Entry;
use xrf_collections::{HashMap, OrderedMap};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XraySearch;
use xrf_xml::{XmlElementSpan, XmlEngineSource, XmlSourceDocument};

use crate::character_file_kind::CharacterFileKind;
use crate::character_finding::CharacterFinding;
use crate::character_finding_kind::CharacterFindingKind;
use crate::character_listed_files::CharacterListedFiles;
use crate::character_profile::CharacterProfile;
use crate::specific_character::SpecificCharacter;

/// Specific characters and profiles a game tree declares, by id in file read order. An unreadable file declares nothing
/// and the rest still read.
#[derive(Debug, Default, Serialize)]
pub struct Characters {
  characters: OrderedMap<String, SpecificCharacter>,
  profiles: OrderedMap<String, CharacterProfile>,
  /// Every character a class profile may pick, by its index in `characters`, in read order.
  random: Vec<usize>,
  /// The same characters by class, for a profile naming one.
  random_by_class: HashMap<String, Vec<usize>>,
}

impl Characters {
  /// Reads exactly the files `system.ltx` lists under `prefix`, characters then profiles, in list order. A missing or
  /// unreadable file becomes a finding.
  pub fn read_listed(
    &mut self,
    search: &XraySearch,
    prefix: &str,
    files: &CharacterListedFiles,
  ) -> Vec<CharacterFinding> {
    let mut findings: Vec<CharacterFinding> = Vec::new();
    // The extended tree's characters each include one of a few shared parts, so a part is read from the tree once, not
    // once for every character naming it.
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

  /// Reads one character file of `kind` with its includes spliced in, and returns findings for read failures and
  /// repeated ids.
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

  /// Returns the finding for a file that failed to open or parse.
  fn find_unreadable(logical_path: &str, error: &XrfError) -> CharacterFinding {
    CharacterFinding {
      kind: CharacterFindingKind::Unreadable,
      logical_path: logical_path.to_owned(),
      message: error.to_string(),
    }
  }

  /// Reads one character file of `kind` from its bytes, with `read_include` reading each `#include`; `logical_path`
  /// names the file in declarations and findings.
  pub fn read_bytes(
    &mut self,
    logical_path: &str,
    source: &[u8],
    kind: CharacterFileKind,
    read_include: &mut dyn FnMut(&str) -> XrfResult<Vec<u8>>,
  ) -> Vec<CharacterFinding> {
    let document: XrfResult<XmlSourceDocument> = XmlEngineSource::parse(source, read_include);

    match document {
      Ok(document) => self.read_root(document.get_root(), logical_path, kind),
      Err(error) => vec![Self::find_unreadable(logical_path, &error)],
    }
  }

  fn read_root(&mut self, root: &XmlElementSpan, logical_path: &str, kind: CharacterFileKind) -> Vec<CharacterFinding> {
    match kind {
      CharacterFileKind::Characters => root
        .children_named(SpecificCharacter::ELEMENT)
        .filter_map(|element| SpecificCharacter::read(element, logical_path))
        .filter_map(|character| self.insert_character(character, logical_path))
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

  /// Keeps the first declaration of a character, and files a random one under its class for the profiles picking by it.
  fn insert_character(&mut self, character: SpecificCharacter, logical_path: &str) -> Option<CharacterFinding> {
    let index: usize = self.characters.len();
    let random: Option<Option<String>> = character.is_random().then(|| character.get_class().map(str::to_owned));
    let finding: Option<CharacterFinding> = Self::insert(
      &mut self.characters,
      "Character",
      character.get_id().to_owned(),
      character,
      logical_path,
    );

    if finding.is_none()
      && let Some(class) = random
    {
      self.random.push(index);

      if let Some(class) = class {
        self.random_by_class.entry(class).or_default().push(index);
      }
    }

    finding
  }

  /// Keeps the first declaration of an id, as the engine does, and returns a finding for repeats.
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

  /// Returns specific characters by id in file read order, the engine's index order.
  pub fn get_characters(&self) -> &OrderedMap<String, SpecificCharacter> {
    &self.characters
  }

  /// Returns profiles by id in file read order.
  pub fn get_profiles(&self) -> &OrderedMap<String, CharacterProfile> {
    &self.profiles
  }

  /// Returns the first specific character declared with `id`.
  pub fn find_character(&self, id: &str) -> Option<&SpecificCharacter> {
    self.characters.get(id)
  }

  /// Returns the first profile declared with `id`.
  pub fn find_profile(&self, id: &str) -> Option<&CharacterProfile> {
    self.profiles.get(id)
  }

  /// Returns every character an NPC of `profile` may be: the pinned one, or every character of its class. The engine
  /// narrows these at spawn by rank, reputation and characters in use.
  pub fn resolve_profile(&self, profile: &CharacterProfile) -> Vec<&SpecificCharacter> {
    if let Some(id) = profile.get_specific_character() {
      return self.characters.get(id).into_iter().collect();
    }

    let picked: &[usize] = match profile.get_class() {
      Some(class) => self.random_by_class.get(class).map_or(&[], Vec::as_slice),
      None => &self.random,
    };

    picked
      .iter()
      .filter_map(|index| self.characters.get_index(*index).map(|(_, character)| character))
      .collect()
  }

  /// Returns whether an NPC of `profile` can spawn (`CSE_ALifeTraderAbstract::specific_character`). A pinned character
  /// must exist; a class profile needs a `team_default` character of its class, or the engine asserts.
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
