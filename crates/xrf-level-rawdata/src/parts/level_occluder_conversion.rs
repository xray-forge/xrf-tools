use std::collections::BTreeMap;

use xrf_editable_level::EditableObjectTransform;
use xrf_editable_object::EditableObjectFile;
use xrf_error::XrfResult;
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelHomFile, LevelSomFile};
use xrf_math::Vector3d;
use xrf_object_rawdata::{LevelVisualGeometry, ObjectDecompiler, SurfaceDress};

use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::parts::level_sound_occluder_decompile::LevelSoundOccluderDecompile;
use crate::parts::level_sound_occluder_stats::LevelSoundOccluderStats;
use crate::provenance::level_scene_finding::LevelSceneFinding;

/// A level's occluders back into the objects the Build exports them from (`SceneBuilder::BuildHOMModel` and
/// `BuildSOMModel`), each polygon in the level's space, two-sided where the file says so.
///
/// - `level.hom` comes back as `<level>_hom`, an ordinary object of `materials\occ` surfaces, as GSC's `labx8` is.
/// - `level.som` comes back as `<level>_som`, flagged `eoSoundOccluder`, each surface of the library's game material
///   whose sound occlusion factor is the polygon's.
pub struct LevelOccluderConversion;

impl LevelOccluderConversion {
  /// The game material whose faces the Build exports to `level.hom` and leaves out of the level's geometry.
  pub const OCCLUDER_GAME_MATERIAL: &'static str = "materials\\occ";

  /// How GSC dressed `labx8`'s occluder object, which both objects take beside their game materials.
  pub const OCCLUDER_TEXTURE: &'static str = "prop\\prop_fake_occ";
  pub const OCCLUDER_SHADER: &'static str = "default";

  /// `level.hom` as `<level>_hom`: one surface of `materials\occ`, two-sided where its polygons are, at the origin.
  ///
  /// # Errors
  ///
  /// Returns an error when the decompile refuses the polygons.
  pub fn decompile_hom(name: &str, file: &LevelHomFile) -> XrfResult<Option<LevelDecompiledObject>> {
    let polygons: Vec<OccluderPolygon> = file
      .polygons
      .iter()
      .map(|polygon| OccluderPolygon {
        vertices: polygon.vertices,
        is_two_sided: polygon.flags != 0,
      })
      .collect();

    Self::decompile(
      Self::get_hom_reference(name),
      LevelHomFile::FILE_NAME,
      [(String::from(Self::OCCLUDER_GAME_MATERIAL), polygons)].into(),
      0,
    )
  }

  /// Why `level.hom` cannot come back as `<level>_hom`, where `game_materials`, the library the scene is built with,
  /// hold no `materials\occ`: the Build would stop on its surface's game material (Clear Sky's library has none). None
  /// where the library holds it, or no library is known.
  pub fn refuse_hom(name: &str, game_materials: Option<&GameMtlFile>) -> Option<LevelSceneFinding> {
    game_materials?
      .find_material_by_name(Self::OCCLUDER_GAME_MATERIAL)
      .is_none()
      .then(|| LevelSceneFinding {
        file: String::from(LevelHomFile::FILE_NAME),
        object: Self::get_hom_reference(name),
        reason: format!(
          "The game materials hold no {0}, which the occluder object's surface takes, so no Build could take it back; \
           decompile with game materials holding {0}, such as Call of Pripyat's, to keep the occluders",
          Self::OCCLUDER_GAME_MATERIAL
        ),
      })
  }

  fn get_hom_reference(name: &str) -> String {
    format!("levels\\{name}\\{name}_hom")
  }

  /// `level.som` as `<level>_som`, flagged a sound occluder: a surface per game material of `game_materials` whose
  /// sound occlusion factor is a polygon's, two-sided where its polygons are.
  ///
  /// # Errors
  ///
  /// Returns an error when the decompile refuses the polygons.
  pub fn decompile_som(
    name: &str,
    file: &LevelSomFile,
    game_materials: Option<&GameMtlFile>,
  ) -> XrfResult<LevelSoundOccluderDecompile> {
    let mut stats: LevelSoundOccluderStats = LevelSoundOccluderStats {
      polygons: file.polygons.len(),
      ..LevelSoundOccluderStats::default()
    };
    let mut by_material: BTreeMap<String, Vec<OccluderPolygon>> = BTreeMap::new();

    for polygon in &file.polygons {
      let material: String = match Self::find_material_by_factor(game_materials, polygon.occlusion) {
        Some(material) => material,
        None => {
          if !stats
            .unmatched_factors
            .iter()
            .any(|factor| factor.to_bits() == polygon.occlusion.to_bits())
          {
            stats.unmatched_factors.push(polygon.occlusion);
          }

          String::from(SurfaceDress::DEFAULT_SETTING)
        }
      };

      by_material.entry(material).or_default().push(OccluderPolygon {
        vertices: polygon.vertices,
        is_two_sided: polygon.is_two_sided != 0,
      });
    }

    Ok(LevelSoundOccluderDecompile {
      object: Self::decompile(
        format!("levels\\{name}\\{name}_som"),
        LevelSomFile::FILE_NAME,
        by_material,
        EditableObjectFile::SOUND_OCCLUDER_FLAG,
      )?,
      stats,
    })
  }

  /// The game material of the lowest number whose sound occlusion factor is `factor`, bit for bit.
  fn find_material_by_factor(game_materials: Option<&GameMtlFile>, factor: f32) -> Option<String> {
    game_materials?
      .materials
      .iter()
      .filter(|material| material.sound_occlusion_factor.to_bits() == factor.to_bits())
      .min_by_key(|material| material.id)
      .map(|material| material.name.clone())
  }

  /// An object at the origin of `flags` holding the polygons of each game material, a two-sided polygon given with its
  /// mirror so the decompile folds the two into one two-sided face.
  fn decompile(
    reference: String,
    source: &'static str,
    by_material: BTreeMap<String, Vec<OccluderPolygon>>,
    flags: u32,
  ) -> XrfResult<Option<LevelDecompiledObject>> {
    let mut geometry: Vec<LevelVisualGeometry> = Vec::new();

    for (material, polygons) in by_material {
      let dress: SurfaceDress = SurfaceDress {
        compiler_shader: String::from(Self::OCCLUDER_SHADER),
        game_material: material,
      };
      let triangles: Vec<[Vector3d; 3]> = polygons
        .iter()
        .flat_map(|polygon| {
          let [first, second, third] = polygon.vertices;

          std::iter::once(polygon.vertices).chain(polygon.is_two_sided.then_some([first, third, second]))
        })
        .collect();

      geometry.extend(LevelVisualGeometry::of_triangles(
        Self::OCCLUDER_TEXTURE,
        Self::OCCLUDER_SHADER,
        &dress,
        &triangles,
      ));
    }

    if geometry.is_empty() {
      return Ok(None);
    }

    let mut decompile = ObjectDecompiler::decompile_level_geometry(&geometry)?;
    let object: &mut EditableObjectFile = &mut decompile.object;

    object.flags |= flags;

    Ok(Some(LevelDecompiledObject {
      reference,
      transform: EditableObjectTransform::default(),
      source: String::from(source),
      decompile,
    }))
  }
}

/// An occluder's polygon, told of which sides it occludes from.
struct OccluderPolygon {
  vertices: [Vector3d; 3],
  is_two_sided: bool,
}
