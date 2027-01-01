use std::sync::Arc;
use std::time::Instant;

use xray_level::{LevelPsStaticFile, LevelPsStaticPlacement};
use xray_particles::ParticlesFile;
use xray_spawn::{AlifeObject, AlifeObjectInherited, AlifeObjectItemArtefact, AlifeObjectMotion, ClsId};
use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_level_source::{
  LevelEnvironmentPart, LevelSource, LevelSpawnPart, LevelSpawnVisualsPart, LevelTextureReference, SelectedLevel,
};
use xrf_ltx::{Ltx, Section};
use xrf_material::ParticleMaterial;
use xrf_material_xray_import::{XrayMaterialImport, XraySurfaceResolver, XrayTextureScope};
use xrf_math::Vector3d;
use xrf_particles::ParticleLibrary;
use xrf_renderer_contract::RenderParticleSprite;
use xrf_renderer_xray_import::XrayParticleSpriteImport;
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;
use xrf_visual::{VisualRestPose, VisualTransform};
use xrf_world::{WorldParticlePlacement, WorldParticleSource};

use crate::parts::PackedLevelParticles;
use crate::report::LevelPresentationReport;
use crate::weather::LevelWorldAmbients;

/// Change event name of the particles part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_PARTICLES_PART: &str = "particles";

/// Session part recording the inputs of a level's particle systems; the renderer holds the systems.
///
/// The inputs are the game library, `level.ps_static`, and the effect shaders and textures.
pub struct LevelParticlesPart;

impl SessionPart for LevelParticlesPart {
  type Value = ();

  const NAME: &'static str = LEVEL_PARTICLES_PART;

  const IS_POOLED: bool = false;

  const DEPENDENCIES: &'static [SessionPartId] = &[
    SessionPartId::of::<LevelEnvironmentPart>(),
    SessionPartId::of::<LevelSpawnPart>(),
    SessionPartId::of::<LevelSpawnVisualsPart>(),
  ];
}

impl LevelParticlesPart {
  /// Height in metres by which `CLevel::Load_GameSpecific_After` lifts planted systems.
  const PLANTED_LIFT: f32 = 0.01;

  /// Reads the particle library with every effect's material, and places the level's planted, zone and artefact
  /// systems.
  ///
  /// # Errors
  ///
  /// Returns an error when the library or a present `level.ps_static` cannot be read; an unreadable spawn only leaves
  /// out zones and artefacts.
  pub(crate) fn pack(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    sections: Option<&Ltx>,
  ) -> XrfResult<PackedLevelParticles> {
    current
      .parts
      .record_read::<Self, _>(search, |search| Self::pack_recorded(current, search, sections))
  }

  /// Places a `level.ps_static` system, lifted off the ground.
  pub(crate) fn place_planted(placement: &LevelPsStaticPlacement) -> WorldParticlePlacement {
    let mut transform: [f32; 16] = placement.transform.values;

    // Column-major: `Fmatrix` rows are its columns, and the translation is the last.
    transform[13] += Self::PLANTED_LIFT;

    WorldParticlePlacement {
      source: WorldParticleSource::Static {
        name: placement.effect.clone(),
      },
      transform,
      motion: None,
    }
  }

  /// Packs the particle systems, reading everything through `search`.
  fn pack_recorded(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    sections: Option<&Ltx>,
  ) -> XrfResult<PackedLevelParticles> {
    let started: Instant = Instant::now();
    let library: ParticleLibrary = Self::read_library(search)?;
    let mut placements: Vec<WorldParticlePlacement> = Self::read_planted(&current.source, search)?;

    // todo: Play the systems of space restrictors whose logic starts in `sr_particle` (`name` at `path`'s points, after
    //  each point's delay, `looped` or once), as the b53 steam field's do; condition switches would stay unread.

    // Without the configs no zone or artefact names its particles; the reader of the configs logged why.
    match (LevelSpawnPart::get(current, search), sections) {
      (Ok(spawn), Some(sections)) => LevelSpawnVisualsPart::with_reader(current, search, |visuals| {
        let mut pose_visual = |name: &str| visuals.get(name).ok().and_then(|it| it.rest.clone());

        placements.extend(spawn.list_kept().filter_map(|it| {
          Self::place_zone(it, sections).or_else(|| Self::place_artefact(it, sections, &mut pose_visual))
        }));
      }),
      (Err(error), _) => LevelPresentationReport::missing_zone_particles(&current.source, &error),
      (Ok(_), None) => {}
    }

    // The weather read logs unreadable configs.
    let ambient_particles: Vec<String> = LevelEnvironmentPart::get(current, search)
      .map(|environment| LevelWorldAmbients::list_particles(&environment.catalog))
      .unwrap_or_default();
    let scope: XrayTextureScope = current.source.get_texture_scope();
    let resolver: XraySurfaceResolver = XraySurfaceResolver::open(search, scope.clone());
    let mut references: BTreeSet<String> = BTreeSet::new();

    Self::report_unknown_effects(&library, &placements, &ambient_particles);

    // Every effect is described, as in `CPSLibrary::OnCreate`, because the game names effects the level does not, such
    // as muzzle flames and hit sparks. An effect without a sprite draws nothing.
    let sprites: Vec<RenderParticleSprite> = library
      .list_effects()
      .map(|effect| {
        let material: ParticleMaterial = effect.sprite.as_ref().map_or_else(ParticleMaterial::default, |sprite| {
          let textures: Vec<String> = sprite.list_textures();
          let material: ParticleMaterial =
            XrayMaterialImport::read_particle(&resolver.describe(&sprite.shader_name, &textures));

          references.extend(textures);

          material
        });

        XrayParticleSpriteImport::import(effect, material)
      })
      .collect();

    LevelPresentationReport::particles(&current.source, &library, placements.len(), started);

    Ok(PackedLevelParticles {
      textures: references
        .into_iter()
        .map(|reference| LevelTextureReference::locate(&scope, search, reference))
        .collect(),
      library,
      placements,
      sprites,
    })
  }

  fn read_library(search: &XraySearch) -> XrfResult<ParticleLibrary> {
    search
      .read(ParticlesFile::FILE_NAME)
      .and_then(ParticlesFile::read_from_bytes)
      .map(ParticleLibrary::from)
      .map_err(|error| XrfError::invalid(format!("Failed to read '{}': {error}", ParticlesFile::FILE_NAME)))
  }

  /// Reads the systems `level.ps_static` plants in single player; empty when the file is missing.
  fn read_planted(source: &LevelSource, search: &XraySearch) -> XrfResult<Vec<WorldParticlePlacement>> {
    let Some(bytes) = source.read_optional_file(search, LevelPsStaticFile::FILE_NAME)? else {
      return Ok(Vec::new());
    };
    let file: LevelPsStaticFile = LevelPsStaticFile::read_from_bytes(bytes)
      .map_err(|error| source.create_read_error(LevelPsStaticFile::FILE_NAME, &error))?;

    Ok(
      file
        .placements
        .iter()
        .filter(|placement| placement.is_single_player())
        .map(Self::place_planted)
        .collect(),
    )
  }

  /// Places a zone's idle particles at its `XFORM` (`CCustomZone::PlayIdleParticles`), with a torrid zone's motion.
  ///
  /// A campfire with all three effects also carries its disabled and enabling particles.
  pub(crate) fn place_zone(object: &AlifeObject, sections: &Ltx) -> Option<WorldParticlePlacement> {
    object.inherited.get_custom_zone()?;

    let section: &Section = sections.section(&object.header.section)?;
    let read = |key: &str| {
      section
        .get(key)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
    };
    let idle: String = read("idle_particles")?;
    let source: WorldParticleSource = match (
      read("class").as_deref().and_then(ClsId::from_class_name) == Some(ClsId::ZCFire),
      read("disabled_particles"),
      read("enabling_particles"),
    ) {
      (true, Some(disabled), Some(enabling)) => WorldParticleSource::Campfire {
        id: object.header.spawn_id,
        idle,
        disabled,
        enabling,
      },
      _ => WorldParticleSource::Zone {
        id: object.header.spawn_id,
        idle,
      },
    };

    Some(WorldParticlePlacement {
      source,
      transform: VisualTransform::of_spawn(&object.header.position, &object.header.direction)
        .mirrored()
        .to_matrix(),
      motion: object
        .inherited
        .get_zone_motion()
        .and_then(AlifeObjectMotion::get_name)
        .map(str::to_owned),
    })
  }

  /// Places an artefact's `particles` at its visual's root bone (`CArtefact::net_Spawn`), or returns `None` while it is
  /// held.
  ///
  /// The effect stands upright, as `CParticlesPlayer::StartParticles` orients it. `pose_visual` returns a visual's rest
  /// pose; without one the effect plays at the object origin.
  pub(crate) fn place_artefact(
    object: &AlifeObject,
    sections: &Ltx,
    pose_visual: &mut dyn FnMut(&str) -> Option<Arc<VisualRestPose>>,
  ) -> Option<WorldParticlePlacement> {
    if !matches!(object.inherited, AlifeObjectInherited::CseAlifeItemArtefact(_)) || object.header.has_parent() {
      return None;
    }

    let section: &Section = sections.section(&object.header.section)?;
    let idle: String = section
      .get("particles")
      .map(str::trim)
      .filter(|value| !value.is_empty())?
      .to_owned();
    let object_transform: VisualTransform =
      VisualTransform::of_spawn(&object.header.position, &object.header.direction);
    // `LoadParticles` falls back to the root bone without an offset. The bone and the object are in renderer space.
    let root: Option<Vector3d> = object
      .inherited
      .get_visual()
      .and_then(pose_visual)
      .and_then(|pose| pose.get_root().map(|bone| object_transform.apply_to_point(&bone.c)));
    let at: Vector3d = root.unwrap_or(object_transform.c);

    // todo: Play at each bone a visual's `particle_bones` user data names, at its offset, as `LoadParticles` reads
    //  them; every artefact read so far names none, so it plays at its root alone.
    Some(WorldParticlePlacement {
      source: WorldParticleSource::Artefact {
        idle,
        is_detector_hidden: AlifeObjectItemArtefact::is_detector_hidden(section),
      },
      // Mirrored through `z` into engine space, where the simulation runs.
      transform: Self::get_upright_transform(&Vector3d::new(at.x, at.y, -at.z)),
      motion: None,
    })
  }

  /// Returns the column-major engine transform at `position` with its third axis up, as `generate_orthonormal_basis`
  /// builds it: `i` along `+x`, `j` along `-z`.
  fn get_upright_transform(position: &Vector3d) -> [f32; 16] {
    [
      1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, position.x, position.y, position.z, 1.0,
    ]
  }

  /// Logs the names placements and ambients play that the library has neither as an effect nor as a group.
  fn report_unknown_effects(
    library: &ParticleLibrary,
    placements: &[WorldParticlePlacement],
    ambient_particles: &[String],
  ) {
    let names = placements
      .iter()
      .flat_map(|placement| match &placement.source {
        WorldParticleSource::Static { name } => vec![name.as_str()],
        WorldParticleSource::Zone { idle, .. } | WorldParticleSource::Artefact { idle, .. } => vec![idle.as_str()],
        WorldParticleSource::Campfire {
          idle,
          disabled,
          enabling,
          ..
        } => vec![idle.as_str(), disabled.as_str(), enabling.as_str()],
      })
      .chain(ambient_particles.iter().map(String::as_str));

    let unknown: BTreeSet<&str> = names
      .filter(|name| library.get_effect(name).is_none() && library.get_group(name).is_none())
      .collect();

    if !unknown.is_empty() {
      LevelPresentationReport::unknown_particles(&unknown.into_iter().collect::<Vec<&str>>());
    }
  }
}
