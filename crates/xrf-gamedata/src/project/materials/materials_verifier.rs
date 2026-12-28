use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use xray_gamemtl::{GameMtlFile, GameMtlPair};
use xray_spawn::{AlifeObjectInherited, SpawnFile};
use xrf_error::XrfResult;
use xrf_ltx::Ltx;

use crate::project::gamedata_check::GamedataCheck;
use crate::project::gamedata_config_visit::GamedataConfigVisit;
use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;
use crate::project::materials::verify_materials_result::GamedataMaterialsVerificationResult;

/// Materials check: the game material library loads without an engine assertion, and defines every material that the
/// engine, configs and spawn objects name.
pub(crate) struct MaterialsVerifier<'a> {
  options: &'a GamedataProjectVerifyOptions,
  project: &'a GamedataProject,
}

impl<'a> GamedataCheck<'a> for MaterialsVerifier<'a> {
  type Result = GamedataMaterialsVerificationResult;

  fn new(project: &'a GamedataProject, options: &'a GamedataProjectVerifyOptions) -> Self {
    Self { options, project }
  }

  fn verify(&self) -> XrfResult<GamedataMaterialsVerificationResult> {
    self.options.job.check_cancelled()?;

    let started_at: Instant = Instant::now();
    let mut result: GamedataMaterialsVerificationResult = GamedataMaterialsVerificationResult::default();

    match self.project.game_materials() {
      Ok(library) => {
        result.is_library_read = true;
        result.materials_count = library.materials.len() as u32;
        result.pairs_count = library.pairs.len() as u32;

        self.verify_engine_materials(&library, &mut result);
        self.verify_pairs(&library, &mut result);
        self.verify_marks(&library, &mut result);
        self.verify_configs(&library, &mut result);
        self.verify_spawns(&library, &mut result);
      }
      Err(error) => {
        result.findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::MaterialsLibrary,
          GameMtlFile::FILE_NAME,
          format!("Failed to read game material library: {error}"),
        ));
      }
    }

    result
      .findings
      .sort_by(GamedataFindingFactory::cmp_by_asset_path_rule_and_message);
    result.duration = started_at.elapsed();

    self.options.job.check_cancelled()?;

    Ok(result)
  }
}

impl MaterialsVerifier<'_> {
  /// Materials the engine looks up by fixed names: `default` in `Level_load.cpp` and `material_manager.cpp`,
  /// `default_object` in `ModelPool.cpp`, the small box in `PHGeometryOwner.cpp`, and `WEAPON_MATERIAL_NAME` and
  /// `KNIFE_MATERIAL_NAME`. A release build reads past the end of the library for a missing one.
  const ENGINE_MATERIALS: [EngineMaterial; 5] = [
    EngineMaterial {
      name: "default",
      is_dynamic: false,
    },
    EngineMaterial {
      name: "default_object",
      is_dynamic: true,
    },
    EngineMaterial {
      name: "objects\\small_box",
      is_dynamic: false,
    },
    EngineMaterial {
      name: "objects\\bullet",
      is_dynamic: false,
    },
    EngineMaterial {
      name: "objects\\knife",
      is_dynamic: false,
    },
  ];

  /// Key that `CMaterialManager::Load` reads the material of an actor or monster from.
  const MATERIAL_KEY: &'static str = "material";

  fn verify_engine_materials(&self, library: &GameMtlFile, result: &mut GamedataMaterialsVerificationResult) {
    for EngineMaterial { name, is_dynamic } in Self::ENGINE_MATERIALS {
      result.checked_references_count += 1;

      let message: String = match library.find_material_by_name(name) {
        None => format!("The engine looks up material '{name}', which the library does not define"),
        Some(material) if is_dynamic && !material.is_dynamic() => {
          format!("The engine asserts material '{name}' is dynamic, and the library defines it as static")
        }
        Some(_) => continue,
      };

      result.invalid_references_count += 1;
      result.findings.push(GamedataFindingFactory::for_asset(
        GamedataVerificationRule::MaterialsEngine,
        GameMtlFile::FILE_NAME,
        message,
      ));
    }
  }

  /// Verifies that every pair names two defined materials and has no list over the engine's limit.
  /// `CGameMtlLibrary::Load` reads past its table for an undefined number, and `SGameMtlPair::Load` asserts on a longer
  /// list.
  fn verify_pairs(&self, library: &GameMtlFile, result: &mut GamedataMaterialsVerificationResult) {
    for pair in &library.pairs {
      if self.options.job.is_cancelled() {
        return;
      }

      for material in [pair.material_a, pair.material_b] {
        result.checked_references_count += 1;

        if library.find_material(material).is_none() {
          result.invalid_references_count += 1;
          result.findings.push(GamedataFindingFactory::for_asset(
            GamedataVerificationRule::MaterialsPair,
            GameMtlFile::FILE_NAME,
            format!(
              "Pair {} names material {material}, which the library does not define",
              library.get_pair_label(pair)
            ),
          ));
        }
      }

      let lists: [(&str, &str, usize); 5] = [
        ("breaking sounds", &pair.breaking_sounds, GameMtlPair::MAX_SOUNDS),
        ("step sounds", &pair.step_sounds, GameMtlPair::MAX_SOUNDS),
        ("collide sounds", &pair.collide_sounds, GameMtlPair::MAX_SOUNDS),
        ("collide particles", &pair.collide_particles, GameMtlPair::MAX_EFFECTS),
        ("collide marks", &pair.collide_marks, GameMtlPair::MAX_EFFECTS),
      ];

      for (label, list, limit) in lists {
        let count: usize = GameMtlPair::split_list(list).len();

        if count > limit {
          result.findings.push(GamedataFindingFactory::for_asset(
            GamedataVerificationRule::MaterialsList,
            GameMtlFile::FILE_NAME,
            format!(
              "Pair {} lists {count} {label}, more than the {limit} the engine loads",
              library.get_pair_label(pair)
            ),
          ));
        }
      }
    }
  }

  /// Verifies each wallmark texture that pairs name, once. The renderer draws a placeholder for a missing one.
  fn verify_marks(&self, library: &GameMtlFile, result: &mut GamedataMaterialsVerificationResult) {
    for (mark, pairs_count) in library.get_list_entries(|pair| &pair.collide_marks) {
      if self.options.job.is_cancelled() {
        return;
      }

      result.checked_references_count += 1;

      if self.project.dds_texture(mark).ok().flatten().is_none() {
        result.invalid_references_count += 1;
        result.findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::MaterialsMark,
          GameMtlFile::FILE_NAME,
          format!("Wallmark texture '{mark}' named by {pairs_count} pairs is missing"),
        ));
      }
    }
  }

  /// Verifies the materials that configs name, in project order.
  fn verify_configs(&self, library: &GameMtlFile, result: &mut GamedataMaterialsVerificationResult) {
    let visits: Vec<GamedataConfigVisit<GamedataMaterialsVerificationResult>> =
      self.project.visit_configs(&self.options.job, |ltx, reported| {
        let mut found: GamedataMaterialsVerificationResult = GamedataMaterialsVerificationResult::default();

        Self::verify_ltx(library, ltx, reported, &mut found);

        found
      });

    // The LTX check reports a config that does not resolve.
    for visit in visits {
      if let Ok(found) = visit.outcome {
        result.checked_references_count += found.checked_references_count;
        result.invalid_references_count += found.invalid_references_count;
        result.findings.extend(found.findings);
      }
    }
  }

  fn verify_ltx(library: &GameMtlFile, ltx: &Ltx, path: &Path, result: &mut GamedataMaterialsVerificationResult) {
    for (section_name, section) in ltx {
      let Some(value) = section.get(Self::MATERIAL_KEY) else {
        continue;
      };

      let name: &str = value.trim();

      result.checked_references_count += 1;

      if library.find_material_by_name(name).is_none() {
        result.invalid_references_count += 1;
        result.findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::MaterialsReference,
          path,
          format!(
            "Unknown game material: [{section_name}] {} = {name}",
            Self::MATERIAL_KEY
          ),
        ));
      }
    }
  }

  /// Verifies the materials of ladders, which `CClimableObject::net_Spawn` looks up by name.
  fn verify_spawns(&self, library: &GameMtlFile, result: &mut GamedataMaterialsVerificationResult) {
    for spawn_path in &self.project.spawn_paths() {
      if self.options.job.is_cancelled() {
        return;
      }

      let spawn: Arc<SpawnFile> = match self.project.read_parsed(spawn_path, SpawnFile::read_from_chunk) {
        Ok(spawn) => spawn,
        // The spawns check reports a spawn file that does not read.
        Err(_) => continue,
      };

      for object in &spawn.alife_spawn.objects {
        let AlifeObjectInherited::CseAlifeObjectClimable(climable) = &object.inherited else {
          continue;
        };

        result.checked_references_count += 1;

        if library.find_material_by_name(&climable.game_material).is_none() {
          result.invalid_references_count += 1;
          result.findings.push(GamedataFindingFactory::for_asset(
            GamedataVerificationRule::MaterialsReference,
            spawn_path,
            format!(
              "Climable object '{}' is made of unknown game material '{}'",
              object.header.name, climable.game_material
            ),
          ));
        }
      }
    }
  }
}

/// Material the engine looks up by a fixed name.
struct EngineMaterial {
  name: &'static str,
  /// Whether the engine asserts that the material is dynamic.
  is_dynamic: bool,
}
