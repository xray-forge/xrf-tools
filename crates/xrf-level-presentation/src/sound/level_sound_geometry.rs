use std::sync::Arc;

use xrf_audio::{AudioMaterial, AudioSceneGeometry, AudioSceneMesh};
use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_gamemtl::{GameMtlAcoustics, GameMtlFile, GameMtlMaterial};
use xrf_level_source::{LevelCollision, LevelCollisionPart, LevelReport, SelectedLevel};
use xrf_renderer_contract::RenderWorkers;
use xrf_session::SessionSnapshot;
use xrf_vfs::{XraySearch, XrayVfsHost};

/// Geometry sound travels through: the level's collision tracer, shared with object lighting and particle collision,
/// and each face's material acoustics (`SGameMtl::MtlAcoustics` or the engine's named set), read on the audio
/// simulation thread. Sound passes through passable faces such as bushes.
pub(crate) struct LevelSoundGeometry {
  level: Arc<SessionSnapshot<SelectedLevel>>,
  host: Arc<XrayVfsHost>,
  /// The application's pool: a tracer the acoustics ask for first builds as wide as it, not on one thread.
  workers: RenderWorkers,
}

impl LevelSoundGeometry {
  pub(crate) fn new(
    level: Arc<SessionSnapshot<SelectedLevel>>,
    host: Arc<XrayVfsHost>,
    workers: RenderWorkers,
  ) -> Self {
    Self { level, host, workers }
  }

  /// Reads game materials by id; empty when the library is unreadable, so faces use the default.
  fn read_materials(search: &XraySearch) -> HashMap<u16, GameMtlMaterial> {
    match search
      .read(GameMtlFile::FILE_NAME)
      .and_then(GameMtlFile::read_from_bytes)
    {
      Ok(library) => library
        .materials
        .into_iter()
        .filter_map(|material| Some((u16::try_from(material.id).ok()?, material)))
        .collect(),
      Err(error) => {
        LevelReport::unreadable_materials(GameMtlFile::FILE_NAME, &error);

        HashMap::new()
      }
    }
  }

  fn get_material(acoustics: GameMtlAcoustics) -> AudioMaterial {
    AudioMaterial {
      absorption: acoustics.absorption,
      scattering: acoustics.scattering,
      transmission: acoustics.transmission,
    }
  }
}

impl AudioSceneGeometry for LevelSoundGeometry {
  fn read_mesh(&self) -> XrfResult<AudioSceneMesh> {
    let search: XraySearch = self.host.search(&self.level.roots)?;
    let collision: Arc<LevelCollision> = self.workers.install(|| LevelCollisionPart::get(&self.level, &search))?;
    let library: HashMap<u16, GameMtlMaterial> = Self::read_materials(&search);
    // Each game material id met, mapped to its mesh material index.
    let mut indices: HashMap<u16, u32> = HashMap::new();
    let mut materials: Vec<AudioMaterial> = Vec::new();
    // The tracer names each face by its index in the form, as the collision's materials follow it.
    let face_materials: Vec<u32> = collision
      .materials
      .iter()
      .map(|id| {
        let material: Option<&GameMtlMaterial> = library.get(id);

        if material.is_some_and(GameMtlMaterial::is_passable) {
          return AudioSceneMesh::OPEN;
        }

        *indices.entry(*id).or_insert_with(|| {
          materials.push(material.map_or_else(AudioMaterial::default, |material| {
            Self::get_material(material.get_acoustics())
          }));

          materials.len() as u32 - 1
        })
      })
      .collect();
    let mesh: AudioSceneMesh = AudioSceneMesh {
      tracer: Arc::clone(&collision.tracer),
      face_materials,
      materials,
    };

    log::info!(
      "The level's sound is shaped by {} of its collision form's {} triangles, in {} materials",
      mesh.get_wall_count(),
      collision.materials.len(),
      mesh.materials.len()
    );

    Ok(mesh)
  }
}
