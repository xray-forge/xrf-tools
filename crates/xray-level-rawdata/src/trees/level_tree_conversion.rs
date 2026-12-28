use xray_editable_level::EditableObjectTransform;
use xray_editable_object::EditableObjectFile;
use xray_level::{LevelFile, LevelVisual};
use xray_object_rawdata::{LevelVisualGeometry, ObjectDecompiler};
use xray_ogf::OgfLodDefinitionChunk;
use xrf_collections::{BTreeMap, HashMap};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Matrix4x4, Vector3d};

use crate::geometry::level_collision_index::LevelCollisionIndex;
use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::level_decompile_context::LevelDecompileContext;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::surfaces::level_surface_inference::LevelSurfaceInference;
use crate::trees::level_lod_strip::LevelLodStrip;
use crate::trees::level_tree_decompile::LevelTreeDecompile;
use crate::trees::level_tree_impostor_atlas::LevelTreeImpostorAtlas;
use crate::trees::level_tree_impostor_frame::LevelTreeImpostorFrame;
use crate::trees::level_tree_impostors::LevelTreeImpostors;
use crate::trees::level_tree_model_impostor::LevelTreeModelImpostor;
use crate::trees::level_tree_placement::LevelTreePlacement;
use crate::trees::level_tree_visual::LevelTreeVisual;

/// Converts a level's trees back into the multi-use objects the Build placed them from (`SceneBuilder::BuildMUObject`).
///
/// xrLC draws a placement as one tree visual per model subdivision, in the model's space with the placement's matrix,
/// under one `MT_LOD` where the model has an impostor. So the visuals under one `MT_LOD`, or else those sharing a
/// matrix, are a placement, and the subdivisions of a placement identify its model.
///
/// Each model is flagged `eoMultipleUsage` and dressed as its first placement lies on the collision form. Where the
/// impostor atlas holds its strips, they are cut out (`lod\lod_<model>`) and the model is flagged `eoUsingLOD`.
pub(crate) struct LevelTreeConversion;

impl LevelTreeConversion {
  /// Reads `visual` as a tree of `sector` under the `MT_LOD` `parent`, or returns `None` when it is not a tree.
  pub(crate) fn read(
    visual: &LevelVisual,
    sector: u16,
    parent: Option<u32>,
    geometry: LevelVisualGeometry,
  ) -> Option<LevelTreeVisual> {
    let (tree, container) = (visual.tree.as_ref()?, visual.geometry.as_ref()?);

    Some(LevelTreeVisual {
      parent,
      sector,
      subdivision: [
        container.vertex_buffer_id,
        container.vertex_base,
        container.index_buffer_id,
        container.index_base,
      ],
      placement: tree.transform,
      geometry,
    })
  }

  /// Decompiles the models and placements of `visuals`.
  ///
  /// Models are named `levels\<name>\<name>_tree_<N>` in order of their first placement, which dresses them and gives
  /// their impostor.
  ///
  /// # Errors
  ///
  /// Returns an error when a model's geometry does not decompile, or a placement's matrix is not a transform.
  pub(crate) fn decompile(
    name: &str,
    visuals: Vec<LevelTreeVisual>,
    mut surfaces: Option<&mut LevelSurfaceInference>,
    mut collision: Option<&mut LevelCollisionIndex>,
    impostors: Option<&LevelTreeImpostors<'_>>,
    context: &mut LevelDecompileContext,
  ) -> XrfResult<LevelTreeDecompile> {
    // Placements in order of their first visual, with sorted subdivisions.
    let mut placements: Vec<(u16, Matrix4x4, Vec<LevelTreeVisual>)> = Vec::new();
    let mut by_key: BTreeMap<PlacementKey, usize> = BTreeMap::new();

    for visual in visuals {
      let key: PlacementKey = match visual.parent {
        Some(parent) => PlacementKey::Parent(parent),
        None => PlacementKey::Matrix(visual.sector, Self::get_matrix_bits(&visual.placement)),
      };
      let index: usize = *by_key.entry(key).or_insert_with(|| {
        placements.push((visual.sector, visual.placement, Vec::new()));
        placements.len() - 1
      });

      placements[index].2.push(visual);
    }

    let mut decompile: LevelTreeDecompile = LevelTreeDecompile {
      models: Vec::new(),
      placements: Vec::with_capacity(placements.len()),
      impostors: Vec::new(),
      frames: Vec::new(),
      findings: Vec::new(),
    };
    // Reference and mesh of each model, by its subdivisions.
    let mut models: BTreeMap<Vec<[u32; 4]>, (String, String)> = BTreeMap::new();

    for (sector, placement, mut visuals) in placements {
      visuals.sort_by_key(|visual| visual.subdivision);

      let subdivisions: Vec<[u32; 4]> = visuals.iter().map(|visual| visual.subdivision).collect();
      let (reference, mesh) = match models.get(&subdivisions) {
        Some(model) => model.clone(),
        None => {
          let reference: String = format!("levels\\{name}\\{name}_tree_{}", models.len());
          let parent: Option<u32> = visuals.first().and_then(|visual| visual.parent);
          let geometry: Vec<LevelVisualGeometry> = visuals
            .into_iter()
            .flat_map(|visual| {
              Self::dress(
                visual.geometry,
                &placement,
                surfaces.as_deref_mut(),
                collision.as_deref_mut(),
              )
            })
            .collect();
          let mut decompiled = ObjectDecompiler::decompile_level_geometry(&geometry)?;

          decompiled.object.flags |= EditableObjectFile::MULTIPLE_USAGE_FLAG;

          if let Some((impostors, parent, lod)) = impostors.and_then(|impostors| {
            let parent: u32 = parent?;

            Some((impostors, parent, *impostors.lods.get(&parent)?))
          }) {
            match impostors.atlas.cut(lod) {
              Ok(impostor) => {
                decompiled.object.flags |= EditableObjectFile::USING_LOD_FLAG;
                decompile.impostors.push(LevelTreeModelImpostor {
                  reference: reference.clone(),
                  impostor,
                });
                decompile.frames.push(LevelTreeImpostorFrame {
                  reference: reference.clone(),
                  lod: parent,
                  placement,
                });
              }
              Err(error) => decompile.findings.push(LevelSceneFinding {
                file: String::from(LevelTreeImpostorAtlas::COLOR_FILE_NAME),
                object: reference.clone(),
                reason: format!("The impostor did not cut, so the model comes back without one: {error}"),
              }),
            }
          }

          let mesh: String = decompiled
            .object
            .meshes
            .iter()
            .flatten()
            .next()
            .map(|mesh| mesh.name.clone())
            .unwrap_or_default();

          decompile.models.push(LevelDecompiledObject {
            reference: reference.clone(),
            transform: EditableObjectTransform::default(),
            source: String::from(LevelFile::FILE_NAME),
            decompile: decompiled,
          });
          models.insert(subdivisions, (reference.clone(), mesh.clone()));
          (reference, mesh)
        }
      };

      context.names.reserve(&reference);
      decompile.placements.push(LevelTreePlacement {
        reference,
        mesh,
        transform: EditableObjectTransform::from_matrix_as_saved(&placement)?,
        sector,
      });
    }

    Ok(decompile)
  }

  /// Fits the box of each model to its impostor ([`Self::fit_impostor_box`]), recording a finding where it does not
  /// fit.
  ///
  /// Models replaced by a library tree are skipped, since the Build puts that impostor in the library object's own box.
  pub(crate) fn fit_impostor_boxes(trees: &mut LevelTreeDecompile, lods: &HashMap<u32, &OgfLodDefinitionChunk>) {
    for frame in std::mem::take(&mut trees.frames) {
      let (Some(model), Some(lod)) = (
        trees.models.iter_mut().find(|model| model.reference == frame.reference),
        lods.get(&frame.lod),
      ) else {
        continue;
      };

      if !Self::fit_impostor_box(&mut model.decompile.object, lod, &frame.placement) {
        trees.findings.push(LevelSceneFinding {
          file: String::from(LevelFile::FILE_NAME),
          object: frame.reference,
          reason: String::from(
            "The impostor's quads stand in no box around the model, so the model is kept with its own box, around \
             which the Build stands them",
          ),
        });
      }
    }
  }

  /// Widens the first mesh's box of `object` to the box behind its impostor, so rebuilt quads match the shipped ones.
  ///
  /// The Build puts impostors in the union of the meshes' saved boxes (`CEditableObject::GetLODFrame`), and the source
  /// box could hold geometry the level does not draw, such as a buried collision trunk. The impostor gives only the
  /// widest half side, which goes on the model's wider axis.
  ///
  /// Returns `false`, changing nothing, when `placement` does not invert or the recovered box does not contain the
  /// model's.
  pub(crate) fn fit_impostor_box(
    object: &mut EditableObjectFile,
    lod: &OgfLodDefinitionChunk,
    placement: &Matrix4x4,
  ) -> bool {
    /// Distance the model's box may exceed the recovered one by, for rounding.
    const TOLERANCE: f32 = 1e-3;

    let Some(inverse) = placement.invert_affine() else {
      return false;
    };
    let Some(held) = object
      .meshes
      .iter()
      .flatten()
      .map(|mesh| mesh.bounds)
      .reduce(|mut held, bounds| {
        held.include_box(&bounds);
        held
      })
    else {
      return false;
    };
    let corners: [Vector3d; 4] = lod.facets[0]
      .vertices
      .each_ref()
      .map(|vertex| inverse.transform_point(&vertex.position));
    let (center, across, half_height) = LevelLodStrip::get_first_frame_extent(&corners);
    let reach = |min: f32, max: f32, middle: f32| (middle - min).max(max - middle);
    let (half_x, half_z) = (
      reach(held.min.x, held.max.x, center.x),
      reach(held.min.z, held.max.z, center.z),
    );
    let (half_x, half_z) = if held.max.x - held.min.x >= held.max.z - held.min.z {
      (across, half_z)
    } else {
      (half_x, across)
    };
    let fitted: Aabb = Aabb {
      min: Vector3d::new(center.x - half_x, center.y - half_height, center.z - half_z),
      max: Vector3d::new(center.x + half_x, center.y + half_height, center.z + half_z),
    };
    let holds: bool = [
      (fitted.min.x, held.min.x),
      (fitted.min.y, held.min.y),
      (fitted.min.z, held.min.z),
    ]
    .iter()
    .all(|(fitted, held)| *fitted <= held + TOLERANCE)
      && [
        (fitted.max.x, held.max.x),
        (fitted.max.y, held.max.y),
        (fitted.max.z, held.max.z),
      ]
      .iter()
      .all(|(fitted, held)| *fitted >= held - TOLERANCE);

    if !holds {
      return false;
    }

    if let Some(mesh) = object.meshes.iter_mut().flatten().next() {
      mesh.bounds.include_box(&fitted);
    }

    true
  }

  /// Dresses `geometry` as it lies in the level under `placement`, keeping the model's own vertices; without an
  /// inference it stays as read.
  fn dress(
    geometry: LevelVisualGeometry,
    placement: &Matrix4x4,
    surfaces: Option<&mut LevelSurfaceInference>,
    collision: Option<&mut LevelCollisionIndex>,
  ) -> Vec<LevelVisualGeometry> {
    let (Some(surfaces), Some(collision)) = (surfaces, collision) else {
      return vec![geometry];
    };
    let mut placed: LevelVisualGeometry = geometry.clone();

    for vertex in &mut placed.vertices {
      vertex.position = placement.transform_point(&vertex.position);
    }

    surfaces
      .dress_tree(collision, placed)
      .into_iter()
      .map(|part| LevelVisualGeometry {
        vertices: geometry.vertices.clone(),
        ..part
      })
      .collect()
  }

  fn get_matrix_bits(matrix: &Matrix4x4) -> [u32; Matrix4x4::ELEMENTS] {
    matrix.values.map(f32::to_bits)
  }
}

/// Key that groups a placement's visuals: the `MT_LOD` parent, or without one the sector and matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PlacementKey {
  Parent(u32),
  Matrix(u16, [u32; Matrix4x4::ELEMENTS]),
}
