use xray_chunk::ChunkDataSource;
use xray_editable_level::{
  EditableCustomObject, EditableObjectPart, EditableObjectTransform, EditablePortalObject, EditableSceneObject,
  EditableSectorItem, EditableSectorObject,
};
use xray_editable_object::{EditableMesh, EditableObjectFile};
use xray_gamemtl::GameMtlFile;
use xray_level::{
  LevelCformFile, LevelFile, LevelGeomFile, LevelGeomSource, LevelSectorComposition, LevelShadersChunk, LevelVisual,
  LevelVisualsChunk,
};
use xray_object_rawdata::{LevelVisualGeometry, ObjectDecompile, ObjectDecompiler, ObjectInference, SurfaceDress};
use xray_ogf::OgfFile;
use xray_spawn::LevelSpawnFile;
use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_math::{Matrix4x4, Vector3d};

use crate::entities::level_entity_conversion::LevelEntityConversion;
use crate::geometry::level_collision_index::LevelCollisionIndex;
use crate::geometry::level_decal_index::LevelDecalIndex;
use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::geometry::level_geometry_decompile::LevelGeometryDecompile;
use crate::geometry::level_geometry_sources::LevelGeometrySources;
use crate::geometry::level_geometry_stats::LevelGeometryStats;
use crate::geometry::level_mesh_merge::LevelMeshMerge;
use crate::geometry::level_mesh_part::LevelMeshPart;
use crate::geometry::level_visual_reader::LevelVisualReader;
use crate::instance::level_instance_cutouts::LevelInstanceCutouts;
use crate::instance::level_instance_library::LevelInstanceLibrary;
use crate::instance::level_instance_placement::LevelInstancePlacement;
use crate::instance::level_instance_recovery::LevelInstanceRecovery;
use crate::instance::level_tree_naming::LevelTreeNaming;
use crate::level_decompile_context::LevelDecompileContext;
use crate::parts::level_breakable_conversion::LevelBreakableConversion;
use crate::parts::level_ladder_conversion::LevelLadderConversion;
use crate::parts::level_occluder_conversion::LevelOccluderConversion;
use crate::parts::level_sound_occluder_decompile::LevelSoundOccluderDecompile;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;
use crate::surfaces::level_surface_inference::LevelSurfaceInference;
use crate::trees::level_tree_conversion::LevelTreeConversion;
use crate::trees::level_tree_decompile::LevelTreeDecompile;
use crate::trees::level_tree_impostors::LevelTreeImpostors;
use crate::trees::level_tree_model_impostor::LevelTreeModelImpostor;
use crate::trees::level_tree_visual::LevelTreeVisual;

/// Decompiles a compiled level's geometry into the objects a scene places, with their sectors and portals.
///
/// Shells, collision and occluders keep the level's coordinates and stand at the origin: a pivot inside a shell would
/// round off low bits and open seams between sectors. Ladders and breakables stand where their packets placed them.
pub struct LevelGeometryConversion;

/// Mesh of the collision object: the sector its faces lie in, its name, and its face count.
struct CollisionMesh {
  sector: u16,
  name: String,
  faces: usize,
}

/// Collision object and its meshes.
struct CollisionObject {
  object: LevelDecompiledObject,
  meshes: Vec<CollisionMesh>,
}

/// Geometry read for one sector, with counts of what was left out.
struct SectorGeometry {
  geometry: Vec<LevelVisualGeometry>,
  /// Tree visuals, each a subdivision of a multi-use model at one placement.
  trees: Vec<LevelTreeVisual>,
  tree_triangles: usize,
  impostors: usize,
  /// Static triangles dropped as copies of wall marks.
  decal_triangles: usize,
  /// Static triangles dropped as needles.
  needle_triangles: usize,
  /// Static triangles taken by placed library objects.
  instance_triangles: usize,
}

impl LevelGeometryConversion {
  /// Colour of a new sector (`CSector::Construct`), since the compiled level keeps none.
  pub const SECTOR_COLOR: [u8; 4] = [255, 255, 255, 0];

  /// Texture of the collision object, as GSC dressed its collision-only props (`prop\prop_fake_kollision`).
  pub const COLLISION_TEXTURE: &'static str = "prop\\prop_fake_kollision";
  /// Engine shader of the collision object.
  pub const COLLISION_ENGINE_SHADER: &'static str = "def_shaders\\def_trans_v";
  /// Compiler shader of the collision object, the only one of the three the Build reads.
  pub const COLLISION_COMPILER_SHADER: &'static str = "def_shaders\\def_kolizion_vertex";

  /// Name prefix of the collision object's meshes, `collision_<sector>`.
  const COLLISION_MESH_PREFIX: &'static str = "collision";

  /// Name prefix of new sectors, as in the editor.
  const SECTOR_PREFIX: &'static str = "sector";
  /// Name prefix of new portals, as in the editor.
  const PORTAL_PREFIX: &'static str = "portal";

  /// Largest excess of a needle's two shorter edges over its longest, relative to it: eight single-precision steps.
  const NEEDLE_TOLERANCE: f64 = 8.0 * f32::EPSILON as f64;

  /// Decompiles a level's geometry into objects and the scene objects placing them:
  ///
  /// - a shell per sector from its static visuals, with a sector per compiled sector and a portal per compiled portal;
  /// - the trees as multi-use objects, with impostor strips where the atlas is given;
  /// - `<level>_collision` from the collision faces no render triangle lies on, where the collision form is given;
  /// - `<level>_hom` and `<level>_som` from the occluders;
  /// - `<level>_ladder_<N>` and `<level>_breakable_<N>` from the spawn list, their packets recorded as folded.
  ///
  /// With `surfaces`, triangles are split and dressed by the game material they lie on; otherwise surfaces take the
  /// editor's defaults. A ladder or breakable that a placed library object makes again folds into that placement, which
  /// needs a game material library.
  ///
  /// The editor drops a sector naming no item (`CSector::LoadStream`) and renumbers the rest. When a sector draws
  /// nothing, it is refused, and the scene gets no sectors or portals at all.
  ///
  /// # Errors
  ///
  /// Returns an error when the level holds no shader table, a sector's visual does not read, an object does not
  /// decompile, or a portal names a missing sector or is no polygon.
  pub fn decompile<D: ChunkDataSource>(
    mut sources: LevelGeometrySources<'_, D>,
    mut surfaces: Option<&mut LevelSurfaceInference>,
    context: &mut LevelDecompileContext,
  ) -> XrfResult<LevelGeometryDecompile> {
    let name: &str = sources.name;
    let mut decompile: LevelGeometryDecompile = LevelGeometryDecompile {
      objects: Vec::new(),
      scene_objects: EditableObjectPart::new(context.guid, Vec::new()),
      sectors: EditableObjectPart::new(context.guid, Vec::new()),
      portals: EditableObjectPart::new(context.guid, Vec::new()),
      stats: LevelGeometryStats::default(),
      instances: Vec::new(),
      trees: Vec::new(),
      textures: Vec::new(),
      findings: Vec::new(),
      folded_entities: Vec::new(),
    };
    let sector_names: Vec<String> =
      Self::decompile_shells::<D>(&mut decompile, &mut sources, surfaces.as_deref_mut(), context)?;

    if let Some(collision) = sources.collision.as_deref() {
      Self::decompile_collision(&mut decompile, name, collision, surfaces.as_deref_mut(), context)?;
    }

    if let Some(hom) = sources.hom {
      decompile.stats.occluder_polygons = hom.polygons.len();

      let game_materials: Option<&GameMtlFile> = surfaces
        .as_deref()
        .map(LevelSurfaceInference::get_game_materials)
        .or(sources.game_materials);

      if let Some(finding) = LevelOccluderConversion::refuse_hom(name, game_materials) {
        decompile.findings.push(finding);
      } else if let Some(object) = LevelOccluderConversion::decompile_hom(name, hom)? {
        decompile.place(object, context);
      }
    }

    if let Some(som) = sources.som {
      let LevelSoundOccluderDecompile { object, stats } = LevelOccluderConversion::decompile_som(
        name,
        som,
        surfaces.as_deref().map(LevelSurfaceInference::get_game_materials),
      )?;

      decompile.stats.sound_occluder_polygons = stats.polygons;
      decompile.stats.unmatched_sound_occlusion_factors = stats.unmatched_factors.len();

      if let Some(object) = object {
        decompile.place(object, context);
      }
    }

    if let Some(spawn) = sources.spawn {
      let cutouts: LevelInstanceCutouts = match surfaces
        .as_deref()
        .map(LevelSurfaceInference::get_game_materials)
        .or(sources.game_materials)
      {
        Some(game_materials) => LevelInstanceCutouts::of(&decompile.instances, game_materials)?,
        None => LevelInstanceCutouts::default(),
      };

      Self::decompile_entities(&mut decompile, name, spawn, sources.breakable_parts, &cutouts, context)?;
    }

    Self::decompile_unplaced_parts(&mut decompile, name, sources.spawn, sources.breakable_parts, context);

    // Leaving one sector out would renumber the rest, so none is written, nor any portal.
    if decompile.stats.empty_sectors == 0 {
      decompile.portals.objects = Self::decompile_portals(sources.level, &sector_names, context)?;
    } else {
      decompile.sectors.objects.clear();
    }

    Ok(decompile)
  }

  /// Decompiles the sectors' shells, trees and library placements, and returns the sectors' names by compiled index,
  /// empty sectors included.
  fn decompile_shells<D: ChunkDataSource>(
    decompile: &mut LevelGeometryDecompile,
    sources: &mut LevelGeometrySources<'_, D>,
    mut surfaces: Option<&mut LevelSurfaceInference>,
    context: &mut LevelDecompileContext,
  ) -> XrfResult<Vec<String>> {
    let (name, level, visuals, source, decals) = (
      sources.name,
      sources.level,
      sources.visuals,
      sources.geom,
      sources.decals,
    );
    let mut collision: Option<&mut LevelCollisionIndex> = sources.collision.as_deref_mut();
    let shaders: &LevelShadersChunk = level
      .shaders
      .as_ref()
      .ok_or_else(|| XrfError::invalid("The level holds visuals but no shader table"))?;
    // `MT_LOD` parent of each tree visual, which identifies its placement.
    let parents: HashMap<u32, u32> = visuals
      .visuals
      .iter()
      .zip(0u32..)
      .filter(|(visual, _)| visual.lod.is_some())
      .flat_map(|(visual, parent)| visual.children.iter().map(move |child| (*child, parent)))
      .collect();
    let mut trees: Vec<LevelTreeVisual> = Vec::new();
    let mut reads: Vec<SectorGeometry> = level
      .get_sectors()
      .iter()
      .zip(0u16..)
      .map(|(sector, index)| {
        let mut read: SectorGeometry = Self::read_sector::<D>(
          visuals,
          (sector.root, index),
          &parents,
          shaders,
          source,
          collision.as_deref_mut(),
        )?;

        trees.append(&mut read.trees);

        if let Some(decals) = decals {
          read.decal_triangles = Self::drop_decals(&mut read.geometry, decals);
        }

        read.needle_triangles = Self::drop_needles(&mut read.geometry);

        match (collision.as_deref_mut(), surfaces.as_deref_mut()) {
          (Some(collision), Some(surfaces)) => {
            read.geometry = std::mem::take(&mut read.geometry)
              .into_iter()
              .flat_map(|geometry| surfaces.dress(collision, geometry))
              .collect();
          }
          (Some(collision), None) => {
            for geometry in &read.geometry {
              for points in Self::list_triangles(geometry, None) {
                collision.find_static(&points);
              }
            }
          }
          (None, _) => {}
        }

        if let Some(collision) = collision.as_deref_mut() {
          let triangles: Vec<[Vector3d; 3]> = read
            .geometry
            .iter()
            .flat_map(|geometry| Self::list_triangles(geometry, None))
            .collect();

          collision.cover_under_static(index, &triangles)?;
        }

        Ok(read)
      })
      .collect::<XrfResult<_>>()?;

    if let Some(library) = sources.library {
      decompile.instances = Self::recover_instances(library, &mut reads, collision.as_deref_mut())?;
      decompile.stats.instances = decompile.instances.len();
      decompile.stats.instance_objects = decompile
        .instances
        .iter()
        .map(|placement| placement.reference.as_str())
        .collect::<BTreeSet<&str>>()
        .len();
    }

    // Collected before any error is returned, so the error is always the first sector's.
    let shells: Vec<XrfResult<(SectorGeometry, Option<ObjectDecompile>)>> = reads
      .into_par_iter()
      .map(|read| {
        let decompile: Option<ObjectDecompile> = if read.geometry.is_empty() {
          None
        } else {
          Some(ObjectDecompiler::decompile_level_geometry(&read.geometry)?)
        };

        Ok((read, decompile))
      })
      .collect();
    let shells: Vec<(SectorGeometry, Option<ObjectDecompile>)> = shells.into_iter().collect::<XrfResult<_>>()?;
    let mut sector_names: Vec<String> = Vec::with_capacity(shells.len());
    let impostors: Option<LevelTreeImpostors<'_>> = sources.impostors.map(|atlas| LevelTreeImpostors {
      atlas,
      lods: visuals
        .visuals
        .iter()
        .zip(0u32..)
        .filter_map(|(visual, index)| Some((index, visual.lod.as_ref()?.as_ref().ok()?)))
        .collect(),
    });
    let mut trees: LevelTreeDecompile =
      LevelTreeConversion::decompile(name, trees, surfaces, collision, impostors.as_ref(), context)?;

    if let Some(library) = sources.library {
      decompile.trees = LevelTreeNaming::name(library, &mut trees);
      decompile.stats.library_tree_models = decompile.trees.len();
    }

    if let Some(impostors) = &impostors {
      LevelTreeConversion::fit_impostor_boxes(&mut trees, &impostors.lods);
    }

    decompile.stats.tree_impostors = trees.impostors.len();
    decompile.findings.append(&mut trees.findings);

    for LevelTreeModelImpostor { reference, impostor } in std::mem::take(&mut trees.impostors) {
      let is_library: bool = decompile.trees.iter().any(|tree| tree.reference == reference);

      for texture in impostor.into_textures(&reference)? {
        decompile.textures.push(LevelSceneTextureFile {
          is_stand_in: is_library,
          ..texture
        });
      }
    }

    // Sector items of the trees' and library objects' placements, by sector.
    let mut placed_items: BTreeMap<u16, Vec<EditableSectorItem>> = BTreeMap::new();
    let mut placed_objects: Vec<EditableSceneObject> = Vec::with_capacity(trees.placements.len());

    for placement in &trees.placements {
      let object_name: String = context.names.get_next_after_file(&placement.reference);

      placed_items
        .entry(placement.sector)
        .or_default()
        .push(EditableSectorItem {
          object: object_name.clone(),
          mesh: placement.mesh.clone(),
        });
      placed_objects.push(EditableSceneObject {
        object: EditableCustomObject::new(object_name, placement.transform),
        reference: placement.reference.clone(),
        flags: 0,
      });
    }

    for placement in &mut decompile.instances {
      let object_name: String = context.names.get_next_after_file(&placement.reference);

      placement.object.clone_from(&object_name);

      for mesh in &placement.meshes {
        placed_items.entry(mesh.sector).or_default().push(EditableSectorItem {
          object: object_name.clone(),
          mesh: mesh.name.clone(),
        });
      }
      placed_objects.push(EditableSceneObject {
        object: EditableCustomObject::new(object_name, placement.transform),
        reference: placement.reference.clone(),
        flags: 0,
      });
    }

    decompile.stats.tree_models = trees.models.len();
    decompile.stats.tree_placements = trees.placements.len();

    for (index, (read, shell)) in shells.into_iter().enumerate() {
      let sector_name: String = context.names.get_next(Self::SECTOR_PREFIX);
      let triangles: usize = read.geometry.iter().map(|it| it.indices.len() / 3).sum();
      let stats: &mut LevelGeometryStats = &mut decompile.stats;
      let placed: Vec<EditableSectorItem> = u16::try_from(index)
        .ok()
        .and_then(|number| placed_items.remove(&number))
        .unwrap_or_default();

      stats.static_triangles += triangles + read.decal_triangles + read.needle_triangles + read.instance_triangles;
      stats.instance_triangles += read.instance_triangles;
      stats.decal_triangles += read.decal_triangles;
      stats.needle_triangles += read.needle_triangles;
      stats.tree_triangles += read.tree_triangles;
      stats.impostors += read.impostors;

      // A sector of only trees or library objects has no shell.
      let Some(shell) = shell else {
        if !placed.is_empty() {
          decompile.sectors.objects.push(EditableSectorObject {
            object: EditableCustomObject::new(sector_name.clone(), EditableObjectTransform::default()),
            color: Self::SECTOR_COLOR,
            is_default: false,
            items: placed,
            map_index: EditableSectorObject::NO_MAP,
          });
          sector_names.push(sector_name);
          continue;
        }

        stats.empty_sectors += 1;
        decompile.findings.push(LevelSceneFinding {
          file: String::from(LevelFile::FILE_NAME),
          object: format!("sector {index}"),
          reason: String::from(
            "The sector draws no static geometry, so no object would name it, and the scene leaves out every sector \
             and portal rather than renumber them",
          ),
        });
        sector_names.push(sector_name);
        continue;
      };
      let (faces, two_sided) = Self::count_faces(&shell);

      stats.faces += faces;
      stats.two_sided_faces += two_sided;
      // A two-sided face stands for a triangle and its mirror; the triangles left over were repeats.
      stats.repeated_triangles += triangles.saturating_sub(faces + two_sided);

      let reference: String = format!("levels\\{name}\\{name}_sector_{index}");

      decompile.sectors.objects.push(EditableSectorObject {
        object: EditableCustomObject::new(sector_name.clone(), EditableObjectTransform::default()),
        color: Self::SECTOR_COLOR,
        is_default: false,
        items: std::iter::once(EditableSectorItem {
          object: reference.clone(),
          mesh: Self::get_mesh(&shell.object).name.clone(),
        })
        .chain(placed)
        .collect(),
        map_index: EditableSectorObject::NO_MAP,
      });
      sector_names.push(sector_name);
      decompile.place(
        LevelDecompiledObject {
          reference,
          transform: EditableObjectTransform::default(),
          source: String::from(LevelGeomFile::FILE_NAME),
          decompile: shell,
        },
        context,
      );
    }

    // Each model is written once, and each placement is its own scene object.
    decompile.objects.extend(trees.models);
    decompile.scene_objects.objects.extend(placed_objects);

    Ok(sector_names)
  }

  /// Finds the objects of `library` placed in the static geometry, and takes their triangles out of `reads`.
  ///
  /// # Errors
  ///
  /// Returns an error when a placement has no transform the editor can save.
  fn recover_instances(
    library: &LevelInstanceLibrary,
    reads: &mut [SectorGeometry],
    collision: Option<&mut LevelCollisionIndex>,
  ) -> XrfResult<Vec<LevelInstancePlacement>> {
    let sectors: Vec<&[LevelVisualGeometry]> = reads.iter().map(|read| read.geometry.as_slice()).collect();
    let recovery: LevelInstanceRecovery = LevelInstanceRecovery::find(library, &sectors, collision)?;

    for (read, taken) in reads.iter_mut().zip(&recovery.taken) {
      for (geometry, triangles) in read.geometry.iter_mut().zip(taken) {
        geometry.indices = geometry
          .indices
          .as_chunks::<3>()
          .0
          .iter()
          .zip(0u32..)
          .filter(|(_, triangle)| triangles.binary_search(triangle).is_err())
          .flat_map(|(corners, _)| *corners)
          .collect();
        read.instance_triangles += triangles.len();
      }

      read.geometry.retain(|visual| !visual.indices.is_empty());
    }

    Ok(recovery.placements)
  }

  /// Decompiles the portals, joining sectors through `sector_names`, indexed by compiled sector.
  fn decompile_portals(
    level: &LevelFile,
    sector_names: &[String],
    context: &mut LevelDecompileContext,
  ) -> XrfResult<Vec<EditablePortalObject>> {
    level
      .get_portals()
      .iter()
      .enumerate()
      .map(|(index, portal)| {
        let sector = |sector: u16| -> XrfResult<String> {
          sector_names.get(usize::from(sector)).cloned().ok_or_else(|| {
            XrfError::invalid(format!(
              "Portal {index} joins sector {sector}, past the level's {}",
              sector_names.len()
            ))
          })
        };
        let polygon: &[Vector3d] = portal.get_polygon().ok_or_else(|| {
          XrfError::invalid(format!(
            "Portal {index} has {} corners, which is no polygon",
            portal.vertex_count
          ))
        })?;

        Ok(EditablePortalObject {
          object: EditableCustomObject::new(
            context.names.get_next(Self::PORTAL_PREFIX),
            EditableObjectTransform::default(),
          ),
          sector_front: sector(portal.sector_front)?,
          sector_back: sector(portal.sector_back)?,
          vertices: polygon.to_vec(),
        })
      })
      .collect()
  }

  /// Reads the static visuals and trees that sector `number` reaches from its root; impostors are only counted.
  fn read_sector<D: ChunkDataSource>(
    visuals: &LevelVisualsChunk,
    (root, number): (u32, u16),
    parents: &HashMap<u32, u32>,
    shaders: &LevelShadersChunk,
    source: &LevelGeomSource<D>,
    mut collision: Option<&mut LevelCollisionIndex>,
  ) -> XrfResult<SectorGeometry> {
    let composition: LevelSectorComposition = LevelSectorComposition::of(visuals, root);
    let mut read: SectorGeometry = SectorGeometry {
      geometry: Vec::new(),
      trees: Vec::new(),
      tree_triangles: 0,
      impostors: 0,
      decal_triangles: 0,
      needle_triangles: 0,
      instance_triangles: 0,
    };

    if let Some(unknown) = composition.unknown.first() {
      return Err(XrfError::invalid(format!(
        "A sector's root {root} reaches visual {unknown}, past the level's {}",
        visuals.visuals.len()
      )));
    }

    for index in composition.drawables {
      let visual: &LevelVisual = &visuals.visuals[index as usize];

      if visual.lod.is_some() {
        read.impostors += 1;
        continue;
      }

      let Some(geometry) = LevelVisualReader::read::<D>(visual, shaders, source)
        .map_err(|error| XrfError::invalid(format!("Visual {index} was not read: {error}")))?
      else {
        continue;
      };

      if visual.tree.is_some() {
        read.tree_triangles += geometry.indices.len() / 3;

        // A trunk's collision faces come back with its tree.
        if let Some(collision) = collision.as_deref_mut() {
          for points in Self::list_triangles(&geometry, visual.get_placement()) {
            collision.find_tree(&points);
          }
        }

        read.trees.extend(LevelTreeConversion::read(
          visual,
          number,
          parents.get(&index).copied(),
          geometry,
        ));
      } else {
        read.geometry.push(geometry);
      }
    }

    Ok(read)
  }

  /// Drops the triangles that copy a wall mark, and returns their count.
  fn drop_decals(geometry: &mut Vec<LevelVisualGeometry>, decals: &LevelDecalIndex) -> usize {
    let mut dropped: usize = 0;

    for visual in geometry
      .iter_mut()
      .filter(|visual| decals.is_decal_texture(&visual.texture))
    {
      let kept: Vec<u16> = Self::list_indexed_triangles(visual)
        .filter(|(_, points)| !decals.holds(&visual.texture, points))
        .flat_map(|(triangle, _)| triangle)
        .collect();

      dropped += (visual.indices.len() - kept.len()) / 3;
      visual.indices = kept;
    }

    geometry.retain(|visual| !visual.indices.is_empty());

    dropped
  }

  /// Drops the needles, and returns their count.
  fn drop_needles(geometry: &mut Vec<LevelVisualGeometry>) -> usize {
    let mut dropped: usize = 0;

    for visual in geometry.iter_mut() {
      let kept: Vec<u16> = Self::list_indexed_triangles(visual)
        .filter(|(_, points)| !Self::is_needle(points))
        .flat_map(|(triangle, _)| triangle)
        .collect();

      dropped += (visual.indices.len() - kept.len()) / 3;
      visual.indices = kept;
    }

    geometry.retain(|visual| !visual.indices.is_empty());

    dropped
  }

  /// Returns whether a triangle is a needle: its two shorter edges add up to its longest within a few single-precision
  /// steps.
  ///
  /// xrLC leaves needles a millimetre or two across along T-junctions. Their area by Heron's formula in single
  /// precision (`CalcArea`) is zero or NaN, and xrLC stops on such a face (`Face::Verify`), so a decompile leaves them
  /// out.
  pub(crate) fn is_needle(points: &[Vector3d; 3]) -> bool {
    let distance = |from: &Vector3d, to: &Vector3d| {
      let (x, y, z) = (
        f64::from(to.x) - f64::from(from.x),
        f64::from(to.y) - f64::from(from.y),
        f64::from(to.z) - f64::from(from.z),
      );

      (x * x + y * y + z * z).sqrt()
    };
    let [a, b, c] = points;
    let mut edges: [f64; 3] = [distance(a, b), distance(a, c), distance(b, c)];

    edges.sort_unstable_by(f64::total_cmp);

    edges[0] + edges[1] - edges[2] <= edges[2] * Self::NEEDLE_TOLERANCE
  }

  /// Returns the indices and points of each triangle, skipping one with an index past the vertices.
  fn list_indexed_triangles(visual: &LevelVisualGeometry) -> impl Iterator<Item = ([u16; 3], [Vector3d; 3])> + '_ {
    visual.indices.as_chunks::<3>().0.iter().filter_map(|triangle| {
      let point = |index: u16| -> Option<Vector3d> { Some(visual.vertices.get(usize::from(index))?.position) };

      Some((
        *triangle,
        [point(triangle[0])?, point(triangle[1])?, point(triangle[2])?],
      ))
    })
  }

  /// Returns the points of each triangle, moved by `placement` if given, skipping one with an index past the vertices.
  fn list_triangles<'a>(
    geometry: &'a LevelVisualGeometry,
    placement: Option<&'a Matrix4x4>,
  ) -> impl Iterator<Item = [Vector3d; 3]> + 'a {
    Self::list_indexed_triangles(geometry).map(move |(_, points)| match placement {
      Some(matrix) => points.map(|point| matrix.transform_point(&point)),
      None => points,
    })
  }

  /// Decompiles the uncovered collision faces into `<level>_collision`, with a mesh `collision_<sector>` that each
  /// sector names, and counts them.
  ///
  /// The faces are dressed as GSC's collision-only props, with their own game material where `surfaces` names it.
  fn decompile_collision(
    decompile: &mut LevelGeometryDecompile,
    name: &str,
    collision: &LevelCollisionIndex,
    surfaces: Option<&mut LevelSurfaceInference>,
    context: &mut LevelDecompileContext,
  ) -> XrfResult {
    decompile.stats.collision_faces = collision.count_faces();
    decompile.stats.tree_collision_faces = collision.count_tree_covered();
    decompile.stats.instance_collision_faces = collision.count_instance_covered();
    decompile.stats.needle_triangles += collision
      .get_uncovered()
      .filter(|(_, face)| Self::is_needle(&collision.get_triangle(face)))
      .count();

    let Some(CollisionObject { object, meshes }) = Self::decompile_collision_object(name, collision, surfaces)? else {
      return Ok(());
    };

    decompile.stats.collision_only_faces = meshes.iter().map(|mesh| mesh.faces).sum();

    for mesh in meshes {
      // With an empty sector no sector is written, so none needs the item.
      if decompile.stats.empty_sectors == 0
        && let Some(sector) = decompile.sectors.objects.get_mut(usize::from(mesh.sector))
      {
        sector.items.push(EditableSectorItem {
          object: object.reference.clone(),
          mesh: mesh.name,
        });
      }
    }

    decompile.place(object, context);

    Ok(())
  }

  /// Decompiles the uncovered collision faces without needles, or returns `None` when there are none.
  fn decompile_collision_object(
    name: &str,
    collision: &LevelCollisionIndex,
    mut surfaces: Option<&mut LevelSurfaceInference>,
  ) -> XrfResult<Option<CollisionObject>> {
    let mut by_sector: BTreeMap<u16, BTreeMap<u16, Vec<[Vector3d; 3]>>> = BTreeMap::new();

    for (_, face) in collision.get_uncovered() {
      let triangle: [Vector3d; 3] = collision.get_triangle(face);

      if Self::is_needle(&triangle) {
        continue;
      }

      by_sector
        .entry(face.sector)
        .or_default()
        .entry(face.material)
        .or_default()
        .push(triangle);
    }

    let mut parts: Vec<LevelMeshPart> = Vec::with_capacity(by_sector.len());
    let mut meshes: Vec<CollisionMesh> = Vec::with_capacity(by_sector.len());

    for (sector, materials) in by_sector {
      let mut geometry: Vec<LevelVisualGeometry> = Vec::new();

      for (material, triangles) in materials {
        let dress: SurfaceDress = SurfaceDress {
          compiler_shader: String::from(Self::COLLISION_COMPILER_SHADER),
          game_material: surfaces.as_deref_mut().map_or_else(
            || String::from(SurfaceDress::DEFAULT_SETTING),
            |surfaces| surfaces.get_material_name(Some(material)),
          ),
        };

        geometry.extend(LevelVisualGeometry::of_triangles(
          Self::COLLISION_TEXTURE,
          Self::COLLISION_ENGINE_SHADER,
          &dress,
          &triangles,
        ));
      }

      let faces: usize = geometry.iter().map(|it| it.indices.len() / 3).sum();
      let mesh: String = format!("{}_{sector}", Self::COLLISION_MESH_PREFIX);

      parts.push(LevelMeshPart {
        name: mesh.clone(),
        decompile: ObjectDecompiler::decompile_level_geometry(&geometry)?,
      });
      meshes.push(CollisionMesh {
        sector,
        name: mesh,
        faces,
      });
    }

    Ok(LevelMeshMerge::merge(parts).map(|decompile| CollisionObject {
      object: LevelDecompiledObject {
        reference: format!("levels\\{name}\\{name}_collision"),
        transform: EditableObjectTransform::default(),
        source: String::from(LevelCformFile::FILE_NAME),
        decompile,
      },
      meshes,
    }))
  }

  /// Decompiles each ladder and breakable of `spawn` into an object at its placement, and records its packet as folded.
  ///
  /// One that `cutouts` makes again is folded without an object. One that does not decompile is refused and stays an
  /// entity, as does a breakable without its part. A packet that does not read is skipped here.
  fn decompile_entities(
    decompile: &mut LevelGeometryDecompile,
    name: &str,
    spawn: &LevelSpawnFile,
    parts: &BTreeMap<String, OgfFile>,
    cutouts: &LevelInstanceCutouts,
    context: &mut LevelDecompileContext,
  ) -> XrfResult {
    for object in &spawn.objects {
      let Ok(entity) = object.read_alife_object() else {
        continue;
      };

      if cutouts.is_made(&entity) {
        decompile.folded_entities.push(object.name.clone());
        continue;
      }

      match LevelLadderConversion::decompile(name, decompile.stats.ladders, &entity) {
        Ok(Some(ladder)) => {
          decompile.stats.ladders += 1;
          decompile.stats.ladders_of_default_material += usize::from(ladder.is_material_inferred);
          decompile.folded_entities.push(object.name.clone());
          decompile.place(ladder.object, context);
          continue;
        }
        Ok(None) => {}
        Err(error) => {
          decompile.findings.push(LevelSceneFinding {
            file: String::from(LevelEntityConversion::SPAWN_FILE_NAME),
            object: object.name.clone(),
            reason: format!("The ladder stays an entity: {error}"),
          });
          continue;
        }
      }

      let Some(path) = LevelBreakableConversion::get_part_path(&entity) else {
        continue;
      };
      let Some(part) = parts.get(&path) else {
        decompile.stats.breakables_without_part += 1;
        continue;
      };

      match LevelBreakableConversion::decompile(name, decompile.stats.breakables, &entity, &path, part) {
        Ok(breakable) => {
          decompile.stats.breakables += 1;
          decompile.folded_entities.push(object.name.clone());
          decompile.place(breakable, context);
        }
        Err(error) => decompile.findings.push(LevelSceneFinding {
          file: path,
          object: object.name.clone(),
          reason: format!("The breakable part stays an entity: {error}"),
        }),
      }
    }

    Ok(())
  }

  /// Decompiles each part that no breakable of `spawn` names into an object the scene does not place, refusing one that
  /// does not decompile.
  fn decompile_unplaced_parts(
    decompile: &mut LevelGeometryDecompile,
    name: &str,
    spawn: Option<&LevelSpawnFile>,
    parts: &BTreeMap<String, OgfFile>,
    context: &mut LevelDecompileContext,
  ) {
    let placed: BTreeSet<String> = spawn
      .into_iter()
      .flat_map(|spawn| &spawn.objects)
      .filter_map(|object| LevelBreakableConversion::get_part_path(&object.read_alife_object().ok()?))
      .collect();

    for (path, part) in parts {
      if placed.contains(path) {
        continue;
      }

      match LevelBreakableConversion::decompile_unplaced(name, path, part) {
        Ok(object) => {
          decompile.stats.unplaced_breakables += 1;
          decompile.add_unplaced(object, context);
        }
        Err(error) => decompile.findings.push(LevelSceneFinding {
          file: path.clone(),
          object: path.clone(),
          reason: format!("No breakable places the part, and its glass does not come back: {error}"),
        }),
      }
    }
  }

  /// Returns the only mesh of a decompiled object.
  fn get_mesh(object: &EditableObjectFile) -> &EditableMesh {
    object
      .meshes
      .as_deref()
      .and_then(<[EditableMesh]>::first)
      .expect("a decompiled object holds one mesh")
  }

  /// Counts the faces of a decompiled mesh and the two-sided ones among them, a face halved for the editor
  /// ([`ObjectInference::HalvedFace`]) as one.
  fn count_faces(decompile: &ObjectDecompile) -> (usize, usize) {
    let object: &EditableObjectFile = &decompile.object;
    let mesh: &EditableMesh = Self::get_mesh(object);
    let surfaces = object.surfaces.as_deref().unwrap_or_default();
    let halves: usize = if decompile.inferred.contains(&ObjectInference::HalvedFace) {
      2
    } else {
      1
    };
    let two_sided: usize = mesh
      .surface_faces
      .iter()
      .filter(|faces| {
        surfaces
          .iter()
          .any(|surface| surface.name == faces.surface && surface.is_two_sided())
      })
      .map(|faces| faces.faces.len())
      .sum();

    (mesh.faces.len() / halves, two_sided / halves)
  }
}
