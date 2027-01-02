use std::ops::Range;
use std::sync::Arc;

use xray_chunk::ChunkDataSource;
use xray_level::{
  LevelGeomSource, LevelSectorComposition, LevelShadersChunk, LevelVertexPayload, LevelVisual, LevelVisualsChunk,
};
use xray_ogf::{OgfGeometryContainerChunk, OgfTreeDefinitionChunk};
use xrf_collections::btree_map::Entry;
use xrf_error::{XrfError, XrfResult};
use xrf_material::Material;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::{
  StaticGeometryWords, StaticMeshCluster, StaticMeshRange, StaticSector, StaticSectorMesh, StaticSectorPlace,
  StaticSectorSection, StaticSectorSize,
};
use xrf_visual::{VisualIndexWindow, convert_placement};

use crate::sector::gathering::sector_gathering::SectorGathering;
use crate::sector::gathering::sector_index_range::SectorIndexRange;
use crate::sector::gathering::sector_mesh_gathering::SectorMeshGathering;
use crate::sector::gathering::sector_mesh_key::SectorMeshKey;
use crate::sector::gathering::sector_section_gathering::SectorSectionGathering;
use crate::sector::gathering::sector_vertex_range::SectorVertexRange;
use crate::sector::imported_sector::ImportedSector;
use crate::sector::sector_impostors::SectorImpostors;
use crate::sector::sector_surface_table::SectorSurfaceTable;
use crate::sector::sector_vertices::SectorVertices;
use crate::sector::xray_sector_size::XraySectorSize;

/// Import of a level's sectors into the geometry that the renderer draws.
///
/// It needs no device, so a loader thread imports a sector whole.
pub struct XraySectorImport<'a, D: ChunkDataSource> {
  visuals: &'a LevelVisualsChunk,
  surfaces: SectorSurfaceTable<'a>,
  source: &'a LevelGeomSource<D>,
  materials: &'a Arc<[Material]>,
}

impl<'a, D: ChunkDataSource> XraySectorImport<'a, D> {
  /// Default of `ps_r__Tree_SBC`, the correction of a tree's colour terms (`xrRender_console.cpp`).
  const TREE_SCALE_BIAS_CORRECTION: f32 = 1.5;

  /// Factor that `FTreeVisual::Render` applies to that correction under every deferred renderer.
  const DEFERRED_TREE_CORRECTION: f32 = 1.3333;

  /// Most detail bands of a mesh. Each is a separate draw, and more would differ by only a few triangles.
  const MAX_BANDS: usize = 4;

  /// Creates the import of a level whose `materials` stand in the order of its shader table.
  pub fn new(
    visuals: &'a LevelVisualsChunk,
    shaders: Option<&'a LevelShadersChunk>,
    source: &'a LevelGeomSource<D>,
    materials: &'a Arc<[Material]>,
  ) -> Self {
    Self {
      source,
      materials,
      surfaces: SectorSurfaceTable::of(shaders),
      visuals,
    }
  }

  /// Imports everything one sector reaches.
  pub fn import(&self, sector: u32, composition: &LevelSectorComposition) -> ImportedSector {
    let size: StaticSectorSize = XraySectorSize::measure(self.visuals, composition);
    // A damaged header can declare more vertices than the level has.
    let baked_vertices: u64 = size.baked_vertices.min(self.source.get_file().get_vertices_count());
    let mut gathering: SectorGathering = SectorGathering::with_capacity(baked_vertices as usize);
    let impostors: SectorImpostors = self.gather_impostors(composition, &mut gathering);

    for index in &composition.drawables {
      let Some(visual) = self.visuals.visuals.get(*index as usize) else {
        continue;
      };
      let Some(container) = &visual.geometry else {
        continue;
      };

      // A visual with a placement stands in many places: its mesh is read once below for all of them.
      let gathered: XrfResult = match &visual.tree {
        Some(tree) => {
          let place: StaticSectorPlace = Self::read_place(tree, impostors.parents.get(index).copied());

          self.gather_place(*index, visual, container, place, &mut gathering)
        }
        None => self.gather_baked(visual, container, &mut gathering),
      };

      if let Err(error) = gathered {
        gathering.skip(*index, &error);
      }
    }

    self.build(sector, gathering, impostors)
  }

  /// Gathers the impostors of the sector's `MT_LOD` visuals, those of one surface after each other.
  ///
  /// A visual whose impostor cannot be read is skipped, and its trees have none.
  fn gather_impostors(&self, composition: &LevelSectorComposition, gathering: &mut SectorGathering) -> SectorImpostors {
    let mut impostors: SectorImpostors = SectorImpostors::default();
    let mut lods: Vec<(u32, &LevelVisual)> = composition
      .hierarchies
      .iter()
      .filter_map(|index| Some((*index, self.visuals.visuals.get(*index as usize)?)))
      .filter(|(_, visual)| visual.lod.is_some())
      .collect();

    lods.sort_unstable_by_key(|(index, visual)| (visual.header.shader_id, *index));

    for (index, visual) in lods {
      match &visual.lod {
        Some(Ok(definition)) => impostors.push(visual, definition, &self.surfaces),
        Some(Err(error)) => gathering.skip(
          index,
          &XrfError::invalid(format!("carries an impostor that could not be read: {error}")),
        ),
        None => {}
      }
    }

    impostors
  }

  /// Gathers a visual that stands in one place into the section of its surface.
  fn gather_baked(
    &self,
    visual: &LevelVisual,
    container: &OgfGeometryContainerChunk,
    gathering: &mut SectorGathering,
  ) -> XrfResult {
    // The indices of a progressive mesh hold all its windows. A section draws one range, so only the finest window is
    // baked.
    let window: VisualIndexWindow = visual
      .get_full_detail_window(self.source.get_file())?
      .map_or(VisualIndexWindow::whole(container.index_count), |window| {
        VisualIndexWindow::of_triangles(window.offset, window.triangles)
      });
    let base: u32 = self.gather_vertices(container, gathering)?;
    let indices: Vec<u32> =
      SectorIndexRange::of(container).read_window(self.source, window, container.vertex_count, base)?;
    let section: &mut SectorSectionGathering = gathering.sections.entry(visual.header.shader_id).or_default();

    section.runs.push(indices.len() as u32);
    section.indices.extend(indices);

    Ok(())
  }

  /// Reads a visual's vertices unless another visual has, and returns the first of them.
  fn gather_vertices(&self, container: &OgfGeometryContainerChunk, gathering: &mut SectorGathering) -> XrfResult<u32> {
    let range: SectorVertexRange = SectorVertexRange::of(container);

    if let Some(base) = gathering.ranges.get(&range) {
      return Ok(*base);
    }

    let base: u32 = gathering.vertices.get_count();

    gathering.vertices.push(&range.read(self.source)?)?;
    gathering.ranges.insert(range, base);

    Ok(base)
  }

  /// Gathers a place of a mesh. Every place uses the windows of the first one.
  fn gather_place(
    &self,
    index: u32,
    visual: &LevelVisual,
    container: &OgfGeometryContainerChunk,
    place: StaticSectorPlace,
    gathering: &mut SectorGathering,
  ) -> XrfResult {
    let mesh: &mut SectorMeshGathering = match gathering
      .meshes
      .entry(SectorMeshKey::of(container, visual.header.shader_id))
    {
      Entry::Occupied(entry) => entry.into_mut(),
      Entry::Vacant(entry) => entry.insert(SectorMeshGathering {
        visuals: Vec::new(),
        places: Vec::new(),
        windows: self.read_windows(visual, container.index_count)?,
      }),
    };

    mesh.visuals.push(index);
    mesh.places.push(place);

    Ok(())
  }

  /// Reads where a tree stands, with the scale and the offset of its hemisphere byte as `FTreeVisual` binds them in
  /// `c_scale.w` and `c_bias.w`.
  fn read_place(tree: &OgfTreeDefinitionChunk, impostor: Option<u32>) -> StaticSectorPlace {
    let correction: f32 =
      Self::TREE_SCALE_BIAS_CORRECTION * Self::DEFERRED_TREE_CORRECTION * OgfTreeDefinitionChunk::COLOR_SCALE;

    StaticSectorPlace {
      transform: Mat4::from_cols_slice(&convert_placement(&tree.transform).values),
      sky_visibility_scale: tree.scale.hemi * correction,
      sky_visibility_offset: tree.bias.hemi * correction,
      impostor,
    }
  }

  /// Returns the windows of a mesh, finest first: its slide windows, or all its indices when it has none.
  fn read_windows(&self, visual: &LevelVisual, index_count: u32) -> XrfResult<Vec<VisualIndexWindow>> {
    Ok(visual.get_windows(self.source.get_file())?.map_or_else(
      || vec![VisualIndexWindow::whole(index_count)],
      |windows| {
        windows
          .iter()
          .map(|window| VisualIndexWindow::of_triangles(window.offset, window.triangles))
          .collect()
      },
    ))
  }

  /// Lays out what was gathered, and reads each mesh that stands in many places.
  fn build(&self, sector: u32, mut gathering: SectorGathering, impostors: SectorImpostors) -> ImportedSector {
    let index_count: usize = gathering.sections.values().map(|section| section.indices.len()).sum();
    let mut indices: Vec<u32> = Vec::with_capacity(index_count);
    let mut sections: Vec<StaticSectorSection> = Vec::with_capacity(gathering.sections.len());
    let mut meshes: Vec<StaticSectorMesh> = Vec::with_capacity(gathering.meshes.len());

    for (shader_id, section) in std::mem::take(&mut gathering.sections) {
      let start: u32 = indices.len() as u32;

      indices.extend_from_slice(&section.indices);
      sections.push(StaticSectorSection {
        surface: self.surfaces.get(shader_id),
        mesh_count: section.runs.len() as u32,
        range: Self::cut_runs(gathering.vertices.get_words(), &indices, start, &section.runs),
        bounds: gathering.vertices.get_indexed_bounds(&section.indices),
      });
    }

    for (key, mesh) in std::mem::take(&mut gathering.meshes) {
      match self.import_mesh(key, &mesh.windows, mesh.places) {
        Ok(mesh) => meshes.push(mesh),
        Err(error) => mesh.visuals.iter().for_each(|visual| gathering.skip(*visual, &error)),
      }
    }

    ImportedSector {
      sector: StaticSector {
        sector,
        materials: Arc::clone(self.materials),
        baked: StaticGeometryWords {
          words: gathering.vertices.into_words(),
          indices,
        },
        sections,
        meshes,
        impostors: impostors.impostors,
        impostor_surfaces: impostors.surfaces,
      },
      skipped: gathering.skipped,
    }
  }

  /// Cuts the consecutive `runs` of indices from `start` into clusters, none of which spans two runs.
  fn cut_runs(words: &[u32], indices: &[u32], start: u32, runs: &[u32]) -> StaticMeshRange {
    let mut clusters: Vec<StaticMeshCluster> = Vec::new();
    let mut end: u32 = start;

    for run in runs {
      clusters.extend(StaticMeshCluster::cut(words, indices, end..end + run));
      end += run;
    }

    StaticMeshRange {
      indices: start..end,
      clusters,
    }
  }

  /// Reads one mesh in its own space, which its places move it from.
  ///
  /// # Errors
  ///
  /// Returns an error when the mesh or one of its windows cannot be read, which leaves every place of it undrawn.
  fn import_mesh(
    &self,
    key: SectorMeshKey,
    windows: &[VisualIndexWindow],
    places: Vec<StaticSectorPlace>,
  ) -> XrfResult<StaticSectorMesh> {
    let payload: LevelVertexPayload = key.vertices.read(self.source)?;
    let mut vertices: SectorVertices =
      SectorVertices::with_capacity(SectorVertices::layout_of(payload.get_layout()), payload.len());

    vertices.push(&payload)?;

    for window in windows {
      window.check(key.indices.count)?;
    }

    // Of a mesh with one window, only that window is held.
    let held: VisualIndexWindow = match windows {
      [window] => *window,
      _ => VisualIndexWindow::whole(key.indices.count),
    };
    let indices: Vec<u32> = key.indices.read_window(self.source, held, key.vertices.count, 0)?;
    let bands: Vec<StaticMeshRange> = Self::choose_bands(windows)
      .map(|window| {
        let start: u32 = window.offset - held.offset;
        let range: Range<u32> = start..start + window.count;

        StaticMeshRange {
          clusters: StaticMeshCluster::cut(vertices.get_words(), &indices, range.clone()),
          indices: range,
        }
      })
      .collect();

    Ok(StaticSectorMesh {
      surface: self.surfaces.get(key.shader_id),
      layout: vertices.get_layout(),
      geometry: StaticGeometryWords {
        words: vertices.into_words(),
        indices,
      },
      bands,
      detail_steps: windows.len() as u32,
      places,
    })
  }

  /// Returns the windows that the detail bands draw, spread evenly from the finest.
  ///
  /// Each band takes the finest window of its share, so a place is never drawn coarser than the engine draws it
  /// (`FTreeVisual_PM::Render`).
  fn choose_bands(windows: &[VisualIndexWindow]) -> impl Iterator<Item = VisualIndexWindow> {
    let bands: usize = windows.len().min(Self::MAX_BANDS);

    (0..bands).map(move |band| windows[band * windows.len() / bands])
  }
}
