use std::collections::HashSet;

use xrf_character::{
  CharacterFileKind, CharacterFinding, CharacterFindingKind, CharacterListedFiles, CharacterProfile, Characters,
  SpecificCharacter,
};
use xrf_collections::OrderedMap;
use xrf_collections::indexmap::map::Entry;
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_vfs::{XrayLogicalPath, XraySearch};
use xrf_xml::{XmlEngineSource, XmlSourceDocument};

use crate::dialog_listed_files::DialogListedFiles;
use crate::partner::dialog_info_portion::DialogInfoPortion;
use crate::partner::dialog_offer::DialogOffer;
use crate::project::dialog_finding::DialogFinding;
use crate::project::dialog_project::DialogProject;

/// Reads one partner file into the partners, given its logical path.
type PartnerReader = fn(&mut DialogPartners, &XraySearch, &str);

/// A file whose name marks it as holding partners, with the reader its name picks.
struct NamedPartnerFile {
  logical_path: String,
  reader: PartnerReader,
}

/// The talk partners a game tree declares: characters, the profiles naming them, and the info portions opening dialogs.
///
/// Answers which dialogs reach the actor when it talks to an NPC, the way `CActor::UpdateAvailableDialogs` gathers
/// them. Characters and profiles are read by `xrf-character`. A file that cannot be read becomes a finding, as it does
/// for `DialogProject`.
#[derive(Debug, Default)]
pub struct DialogPartners {
  characters: Characters,
  info_portions: OrderedMap<String, DialogInfoPortion>,
  findings: Vec<DialogFinding>,
}

impl DialogPartners {
  /// The finding a file that could not be read becomes.
  pub const UNREADABLE_RULE: &'static str = "dialog.partner-unreadable";
  /// The finding a listed file the tree does not hold becomes.
  pub const MISSING_RULE: &'static str = "dialog.partner-missing";
  /// The finding a second declaration of an id becomes.
  pub const DUPLICATE_RULE: &'static str = "dialog.partner-duplicate";

  const CHARACTERS_FILE_PREFIX: &'static str = "character_desc";
  const PROFILES_FILE_PREFIX: &'static str = "npc_profile";
  const INFO_PORTIONS_FILE_PREFIX: &'static str = "info_";

  /// Read the partners of a project the way it read its dialogs: the files the `system.ltx` lists it was opened over
  /// name, or else every file whose name marks it a partner file.
  ///
  /// # Errors
  ///
  /// Returns an error when the project's dialogs prefix is not a valid logical path.
  pub fn from_project(project: &DialogProject) -> XrfResult<Self> {
    match project.get_listed() {
      Some(listed) => Ok(Self::from_listed(
        project.get_search(),
        project.get_dialogs_prefix(),
        listed,
      )),
      None => Self::from_search(project.get_search(), project.get_dialogs_prefix()),
    }
  }

  /// Read exactly the partner files `system.ltx` lists under a prefix, in list order, as the engine's id index does.
  ///
  /// A listed file the tree does not hold, or one that does not read, becomes a finding.
  pub fn from_listed(search: &XraySearch, prefix: &str, files: &DialogListedFiles) -> Self {
    let mut partners: Self = Self::default();
    let characters: CharacterListedFiles = CharacterListedFiles {
      characters: files.characters.clone(),
      profiles: files.profiles.clone(),
    };
    let findings: Vec<CharacterFinding> = partners.characters.read_listed(search, prefix, &characters);

    partners.add_character_findings(findings);

    for name in &files.info_portions {
      let logical_path: String = DialogListedFiles::resolve_logical_path(prefix, name);

      if matches!(search.find(&logical_path), Ok(None)) {
        partners.findings.push(DialogFinding::new(
          Self::MISSING_RULE,
          Some(logical_path),
          format!("'{name}' is listed in system.ltx, but the tree holds no such file"),
        ));

        continue;
      }

      partners.read_info_portions(search, &logical_path);
    }

    partners
  }

  /// Read every character description, profile list and info portion file a search reaches under a prefix, choosing
  /// them by name, for a tree whose `system.ltx` lists none.
  ///
  /// # Errors
  ///
  /// Returns an error when the prefix is not a valid logical path.
  pub fn from_search(search: &XraySearch, prefix: &str) -> XrfResult<Self> {
    let mut partners: Self = Self::default();

    for file in Self::list_named(search, prefix)? {
      (file.reader)(&mut partners, search, &file.logical_path);
    }

    Ok(partners)
  }

  /// Every file under a prefix whose name marks it a character description, profile list or info portion file, in
  /// engine-identity order, leaving out the parts another such file includes.
  ///
  /// These are the files a tree would declare partners in were every one of them listed, so a caller holding the
  /// `system.ltx` lists can tell which ones the engine never loads.
  ///
  /// # Errors
  ///
  /// Returns an error when the prefix is not a valid logical path.
  pub fn list_named_files(search: &XraySearch, prefix: &str) -> XrfResult<Vec<String>> {
    Ok(
      Self::list_named(search, prefix)?
        .into_iter()
        .map(|file| file.logical_path)
        .collect(),
    )
  }

  fn list_named(search: &XraySearch, prefix: &str) -> XrfResult<Vec<NamedPartnerFile>> {
    // In engine-identity order rather than mount order, since the first of two declarations is the one kept.
    let named: Vec<NamedPartnerFile> = search
      .clone()
      .with_prefix(prefix)?
      .list_files()
      .into_iter()
      .filter(|asset| asset.get_logical_path().has_extension(XrayExtension::Xml))
      .filter_map(|asset| {
        Self::find_reader(asset.get_logical_path().file_name()).map(|reader| NamedPartnerFile {
          logical_path: asset.get_logical_path().as_str().to_owned(),
          reader,
        })
      })
      .collect();

    // A part another file includes is read through that file; Anomaly writes such parts without a root.
    let sources: Vec<Vec<u8>> = named
      .iter()
      .filter_map(|file| search.read(&file.logical_path).ok())
      .collect();
    let included: HashSet<String> = XmlEngineSource::list_included(sources.iter().map(Vec::as_slice))
      .into_iter()
      .filter_map(|path| XrayLogicalPath::normalize(&path).ok())
      .collect();

    Ok(
      named
        .into_iter()
        .filter(|file| !included.contains(&file.logical_path))
        .collect(),
    )
  }

  /// Specific characters by id, in the order their files were read.
  pub fn get_characters(&self) -> &OrderedMap<String, SpecificCharacter> {
    self.characters.get_characters()
  }

  /// Profiles by id, in the order their files were read.
  pub fn get_profiles(&self) -> &OrderedMap<String, CharacterProfile> {
    self.characters.get_profiles()
  }

  /// Every info portion by id, with the dialogs it opens with every NPC, which for most is none.
  pub fn get_info_portions(&self) -> &OrderedMap<String, DialogInfoPortion> {
    &self.info_portions
  }

  pub fn get_findings(&self) -> &[DialogFinding] {
    &self.findings
  }

  pub fn find_profile(&self, id: &str) -> Option<&CharacterProfile> {
    self.characters.find_profile(id)
  }

  /// The characters an NPC of a profile can be, as `Characters::resolve_profile` answers them.
  pub fn resolve_profile(&self, profile: &CharacterProfile) -> Vec<&SpecificCharacter> {
    self.characters.resolve_profile(profile)
  }

  /// Whether an NPC of a profile can be spawned at all, as `Characters::is_profile_resolvable` answers it.
  pub fn is_profile_resolvable(&self, profile: &CharacterProfile) -> bool {
    self.characters.is_profile_resolvable(profile)
  }

  /// Every dialog that reaches the actor when it talks to an NPC of a profile, with each way it does.
  ///
  /// Start dialogs come first, then the characters' actor dialogs, then the dialogs of info portions, each in
  /// declaration order. A dialog reached two ways lists both, since either one offers it.
  pub fn list_offers(&self, profile: &CharacterProfile) -> OrderedMap<String, Vec<DialogOffer>> {
    let characters: Vec<&SpecificCharacter> = self.resolve_profile(profile);
    let mut offers: OrderedMap<String, Vec<DialogOffer>> = OrderedMap::default();

    for character in &characters {
      if let Some(dialog) = character.get_start_dialog() {
        offers.entry(dialog.to_owned()).or_default().push(DialogOffer::Start {
          character: character.get_id().to_owned(),
        });
      }
    }

    for character in &characters {
      for dialog in character.get_actor_dialogs() {
        offers.entry(dialog.clone()).or_default().push(DialogOffer::Actor {
          character: character.get_id().to_owned(),
        });
      }
    }

    for (info, portion) in &self.info_portions {
      for dialog in portion.get_dialogs() {
        offers
          .entry(dialog.clone())
          .or_default()
          .push(DialogOffer::Info { info: info.clone() });
      }
    }

    offers
  }

  /// The reader for a file, by its name, or `None` for a file holding no partners.
  fn find_reader(file_name: &str) -> Option<PartnerReader> {
    if file_name.starts_with(Self::CHARACTERS_FILE_PREFIX) {
      Some(Self::read_characters)
    } else if file_name.starts_with(Self::PROFILES_FILE_PREFIX) {
      Some(Self::read_profiles)
    } else if file_name.starts_with(Self::INFO_PORTIONS_FILE_PREFIX) {
      Some(Self::read_info_portions)
    } else {
      None
    }
  }

  fn read_characters(&mut self, search: &XraySearch, logical_path: &str) {
    let findings: Vec<CharacterFinding> =
      self
        .characters
        .read_file(search, logical_path, CharacterFileKind::Characters);

    self.add_character_findings(findings);
  }

  fn read_profiles(&mut self, search: &XraySearch, logical_path: &str) {
    let findings: Vec<CharacterFinding> = self
      .characters
      .read_file(search, logical_path, CharacterFileKind::Profiles);

    self.add_character_findings(findings);
  }

  /// Report what reading characters found under the rule a dialog partner finding of its kind carries.
  fn add_character_findings(&mut self, findings: Vec<CharacterFinding>) {
    self.findings.extend(findings.into_iter().map(|finding| {
      let rule: &str = match finding.kind {
        CharacterFindingKind::Unreadable => Self::UNREADABLE_RULE,
        CharacterFindingKind::Missing => Self::MISSING_RULE,
        CharacterFindingKind::Duplicate => Self::DUPLICATE_RULE,
      };

      DialogFinding::new(rule, Some(finding.logical_path), finding.message)
    }));
  }

  /// Parse one info portion file with its includes spliced in and keep its info portions, or record why it did not
  /// read.
  fn read_info_portions(&mut self, search: &XraySearch, logical_path: &str) {
    let document: XrfResult<XmlSourceDocument> = search
      .read(logical_path)
      .and_then(|source| XmlEngineSource::parse(&source, &mut |path| search.read(path)));
    let document: XmlSourceDocument = match document {
      Ok(document) => document,
      Err(error) => {
        self.findings.push(DialogFinding::new(
          Self::UNREADABLE_RULE,
          Some(logical_path.to_owned()),
          error.to_string(),
        ));

        return;
      }
    };

    for portion in document
      .root()
      .children_named(DialogInfoPortion::ELEMENT)
      .filter_map(|element| DialogInfoPortion::read(element, logical_path))
    {
      // Kept whether it opens anything or not, so a later declaration of the id is a duplicate either way.
      match self.info_portions.entry(portion.get_id().to_owned()) {
        Entry::Vacant(entry) => {
          entry.insert(portion);
        }
        Entry::Occupied(entry) => self.findings.push(DialogFinding::new(
          Self::DUPLICATE_RULE,
          Some(logical_path.to_owned()),
          format!(
            "Info portion '{}' is declared again, and the first declaration is the one the engine reads",
            entry.key()
          ),
        )),
      }
    }
  }
}
