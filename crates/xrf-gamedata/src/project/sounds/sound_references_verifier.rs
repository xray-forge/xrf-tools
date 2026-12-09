use std::path::{Path, PathBuf};

use xrf_collections::HashSet;
use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::prelude::*;
use xrf_ltx::Ltx;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayLogicalPath};
use xrf_xml::{XmlEngineSource, XmlSourceDocument};

use crate::project::gamedata_config_visit::GamedataConfigVisit;
use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;
use crate::project::sounds::sound_references_verification_result::GamedataSoundReferencesVerificationResult;

pub(crate) struct SoundReferencesVerifier<'a> {
  options: &'a GamedataProjectVerifyOptions,
  project: &'a GamedataProject,
  sound_paths: &'a [String],
}

impl<'a> SoundReferencesVerifier<'a> {
  pub(crate) fn new(
    project: &'a GamedataProject,
    options: &'a GamedataProjectVerifyOptions,
    sound_paths: &'a [String],
  ) -> Self {
    Self {
      options,
      project,
      sound_paths,
    }
  }

  pub(crate) fn verify(&self) -> XrfResult<GamedataSoundReferencesVerificationResult> {
    self.options.job.check_cancelled()?;

    let sound_names: HashSet<String> = Self::read_sound_names(self.sound_paths);
    let sound_roots: HashSet<String> = Self::read_sound_roots(&sound_names);
    let mut result: GamedataSoundReferencesVerificationResult = Default::default();

    self.verify_references_in_configs(&sound_names, &sound_roots, &mut result);
    self.verify_references_in_xml(&sound_names, &sound_roots, &mut result);
    self.verify_references_in_game_materials(&sound_names, &mut result);

    self.options.job.check_cancelled()?;

    Ok(result)
  }

  fn read_sound_names(sound_paths: &[String]) -> HashSet<String> {
    sound_paths
      .iter()
      .filter_map(|path| path.strip_prefix("sounds\\").map(XrayAssetType::sound_reference_name))
      .collect()
  }

  fn read_sound_roots(sound_names: &HashSet<String>) -> HashSet<String> {
    sound_names
      .iter()
      .filter_map(|name| name.split_once('\\').map(|(root, _)| root.to_string()))
      .collect()
  }

  /// Every config's references, taken in the project's order.
  fn verify_references_in_configs(
    &self,
    sound_names: &HashSet<String>,
    sound_roots: &HashSet<String>,
    result: &mut GamedataSoundReferencesVerificationResult,
  ) {
    let visits: Vec<GamedataConfigVisit<GamedataSoundReferencesVerificationResult>> =
      self.project.visit_configs(&self.options.job, |ltx, reported| {
        let mut found: GamedataSoundReferencesVerificationResult = Default::default();

        self.verify_references_in_ltx(sound_names, sound_roots, ltx, reported, &mut found);

        found
      });

    for visit in visits {
      if let Ok(found) = visit.outcome {
        result.merge(found);
      }
    }
  }

  /// Every config XML's `<sound>` references, read as the engine reads each document, on its own worker, and taken in
  /// the tree's order. A part another document includes is checked through that document.
  fn verify_references_in_xml(
    &self,
    sound_names: &HashSet<String>,
    sound_roots: &HashSet<String>,
    result: &mut GamedataSoundReferencesVerificationResult,
  ) {
    // Enumerated and read through the VFS, so an installation's archived UI XML is inspected too.
    let assets: Vec<XrayAsset> = self
      .project
      .entries()
      .into_iter()
      .filter(|location| {
        let logical_path: &XrayLogicalPath = location.get_logical_path();

        logical_path
          .is_under(GamedataProject::CONFIGS_DIRECTORY)
          .unwrap_or(false)
          && logical_path.has_extension(XrayExtension::Xml)
      })
      .collect();

    let sources: Vec<(&XrayAsset, XrfResult<Vec<u8>>)> = assets
      .par_iter()
      .map(|location| (location, self.project.read_bytes(location.get_logical_path().as_str())))
      .collect();
    let included: HashSet<String> =
      XmlEngineSource::list_included(sources.iter().filter_map(|(_, source)| source.as_deref().ok()))
        .into_iter()
        .filter_map(|path| XrayLogicalPath::normalize(&path).ok())
        .collect();

    let found: Vec<GamedataSoundReferencesVerificationResult> = sources
      .into_par_iter()
      .filter(|(location, _)| !included.contains(location.get_logical_path().as_str()))
      .map(|(location, source)| self.verify_references_in_xml_document(sound_names, sound_roots, location, source))
      .collect();

    for found in found {
      result.merge(found);
    }
  }

  /// One XML document's references, reported by its physical path, or by its logical path for an archived entry.
  fn verify_references_in_xml_document(
    &self,
    sound_names: &HashSet<String>,
    sound_roots: &HashSet<String>,
    location: &XrayAsset,
    source: XrfResult<Vec<u8>>,
  ) -> GamedataSoundReferencesVerificationResult {
    let mut found: GamedataSoundReferencesVerificationResult = Default::default();

    if self.options.job.is_cancelled() {
      return found;
    }

    let logical_path: &XrayLogicalPath = location.get_logical_path();
    let path: PathBuf = location
      .to_physical_path()
      .unwrap_or_else(|| PathBuf::from(logical_path.as_str()));

    let document: XmlSourceDocument = match source
      .and_then(|source| XmlEngineSource::parse(&source, &mut |include| self.project.read_bytes(include)))
    {
      Ok(document) => document,
      Err(error) => {
        found.checked_references_count += 1;
        found.invalid_references_count += 1;
        found.findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::SoundsReferences,
          &path,
          format!("Could not inspect XML sound references: {error}"),
        ));

        return found;
      }
    };

    for sound in document.elements_named("sound") {
      if self.options.job.is_cancelled() {
        break;
      }

      let reference: &str = sound.get_text();

      if Self::is_direct_sound_reference(sound_roots, reference) {
        self.verify_reference(sound_names, reference, &path, "<sound>", &mut found);
      }
    }

    found
  }

  /// The sounds material pairs play when broken, stepped on and collided with, each once however many pairs name it.
  /// Every entry is a sound path, so none is screened by its root. Checked only where the library reads; the materials
  /// check reports it otherwise.
  fn verify_references_in_game_materials(
    &self,
    sound_names: &HashSet<String>,
    result: &mut GamedataSoundReferencesVerificationResult,
  ) {
    let Ok(library) = self.project.game_materials() else {
      return;
    };

    for (label, entries) in [
      (
        "breaking sounds",
        library.get_list_entries(|pair| &pair.breaking_sounds),
      ),
      ("step sounds", library.get_list_entries(|pair| &pair.step_sounds)),
      ("collide sounds", library.get_list_entries(|pair| &pair.collide_sounds)),
    ] {
      for (reference, pairs_count) in entries {
        if self.options.job.is_cancelled() {
          return;
        }

        self.verify_reference(
          sound_names,
          reference,
          Path::new(GameMtlFile::FILE_NAME),
          &format!("{label} of {pairs_count} pairs"),
          result,
        );
      }
    }
  }

  fn verify_references_in_ltx(
    &self,
    sound_names: &HashSet<String>,
    sound_roots: &HashSet<String>,
    ltx: &Ltx,
    path: &Path,
    result: &mut GamedataSoundReferencesVerificationResult,
  ) {
    for (section_name, section) in ltx {
      if self.options.job.is_cancelled() {
        break;
      }

      for (key, value) in section {
        if self.options.job.is_cancelled() {
          break;
        }

        if !Self::is_sound_reference_key(key) {
          continue;
        }

        for reference in value.split(',') {
          if self.options.job.is_cancelled() {
            break;
          }

          let reference: &str = reference.trim();

          if !Self::is_direct_sound_reference(sound_roots, reference) {
            continue;
          }

          self.verify_reference(sound_names, reference, path, &format!("[{section_name}] {key}"), result);
        }
      }
    }
  }

  fn verify_reference(
    &self,
    sound_names: &HashSet<String>,
    reference: &str,
    path: &Path,
    location: &str,
    result: &mut GamedataSoundReferencesVerificationResult,
  ) {
    let sound_name: String = XrayAssetType::sound_reference_name(reference);
    result.checked_references_count += 1;

    if Self::sound_reference_exists(sound_names, &sound_name) {
      return;
    }

    result.invalid_references_count += 1;
    result.findings.push(GamedataFindingFactory::for_asset(
      GamedataVerificationRule::SoundsReferences,
      path,
      format!("Unknown sound reference: {location} = {reference}"),
    ));
  }

  fn is_sound_reference_key(key: &str) -> bool {
    key.to_ascii_lowercase().starts_with("snd_")
  }

  fn is_direct_sound_reference(sound_roots: &HashSet<String>, reference: &str) -> bool {
    XrayAssetType::sound_reference_name(reference)
      .split_once('\\')
      .is_some_and(|(root, _)| sound_roots.contains(root))
  }

  fn sound_reference_exists(sound_names: &HashSet<String>, reference: &str) -> bool {
    sound_names.contains(reference)
      || (reference.ends_with('_') && sound_names.iter().any(|name| name.starts_with(reference)))
  }
}

#[cfg(test)]
mod tests {
  use xrf_collections::HashSet;
  use xrf_vfs::XrayAssetType;

  use super::SoundReferencesVerifier;

  #[test]
  fn resolves_exact_and_randomized_sound_references() {
    let names: HashSet<String> = [
      String::from("weapons\\ak74_shot"),
      String::from("monsters\\boar\\boar_idle_1"),
    ]
    .into_iter()
    .collect();

    assert!(SoundReferencesVerifier::sound_reference_exists(
      &names,
      &XrayAssetType::sound_reference_name("sounds/weapons/ak74_shot.ogg")
    ));
    assert!(SoundReferencesVerifier::sound_reference_exists(
      &names,
      &XrayAssetType::sound_reference_name("monsters\\boar\\boar_idle_")
    ));
    assert!(!SoundReferencesVerifier::sound_reference_exists(
      &names,
      &XrayAssetType::sound_reference_name("weapons\\missing")
    ));
  }

  #[test]
  fn only_treats_sound_fields_with_paths_as_direct_references() {
    let sound_roots: HashSet<String> = [String::from("weapons")].into_iter().collect();

    assert!(SoundReferencesVerifier::is_sound_reference_key("snd_shoot"));
    assert!(!SoundReferencesVerifier::is_sound_reference_key("Sound_Vampire_Hit"));
    assert!(SoundReferencesVerifier::is_direct_sound_reference(
      &sound_roots,
      "weapons\\ak74_shot"
    ));
    assert!(!SoundReferencesVerifier::is_direct_sound_reference(
      &sound_roots,
      "fight\\enemy\\enemy_"
    ));
  }
}
