use xray_chunk::ChunkDataSource;
use xray_level::{
  LevelGeomSource, LevelSectorComposition, LevelShadersChunk, LevelVertexLayout, LevelVertexPayload, LevelVisual,
  LevelVisualsChunk,
};
use xray_ogf::{OgfGeometryContainerChunk, OgfLodDefinitionChunk, OgfTreeDefinitionChunk};
use xrf_collections::BTreeMap;
use xrf_collections::btree_map::Entry;
use xrf_error::{XrfError, XrfResult};

use crate::data::sector::instance::sector_instance_group::SectorInstanceGroup;
use crate::data::sector::instance::sector_progressive::SectorProgressive;
use crate::data::sector::sector_attributes::SectorAttributes;
use crate::data::sector::sector_description::SectorDescription;
use crate::data::sector::sector_geometry::SectorGeometry;
use crate::data::sector::sector_section::SectorSection;
use crate::data::sector::sector_skip::SectorSkip;
use crate::data::visual::bounds::visual_bounds::VisualBounds;
use crate::data::visual::geometry::visual_clusters::VisualClusters;
use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;
use crate::data::visual::geometry::visual_section::VisualSection;
use crate::data::visual::geometry::visual_skip_cause::VisualSkipCause;
use crate::pack::buffer::visual_buffer_builder::VisualBufferBuilder;
use crate::pack::buffer::visual_cluster_table::VisualClusterTable;
use crate::pack::buffer::visual_index_window::VisualIndexWindow;
use crate::pack::sector::gathering::sector_gathering::SectorGathering;
use crate::pack::sector::gathering::sector_index_range::SectorIndexRange;
use crate::pack::sector::gathering::sector_instance_gathering::SectorInstanceGathering;
use crate::pack::sector::gathering::sector_instance_key::SectorInstanceKey;
use crate::pack::sector::gathering::sector_section_gathering::SectorSectionGathering;
use crate::pack::sector::gathering::sector_vertex_range::SectorVertexRange;
use crate::pack::sector::sector_impostor_arrays::SectorImpostorArrays;
use crate::pack::sector::sector_package::SectorPackage;
use crate::pack::sector::sector_surface_table::SectorSurfaceTable;
use crate::pack::sector::sector_vertex_arrays::SectorVertexArrays;
use crate::pack::visual_conversion::convert_placement;

/// Packs the drawables of level sectors, one buffer per sector.
pub struct SectorPacker<'a, D: ChunkDataSource> {
  visuals: &'a LevelVisualsChunk,
  surfaces: SectorSurfaceTable<'a>,
  source: &'a LevelGeomSource<D>,
}

impl<'a, D: ChunkDataSource> SectorPacker<'a, D> {
  /// Default of `ps_r__Tree_SBC`, the correction of a tree's colour terms (`xrRender_console.cpp`).
  const TREE_SCALE_BIAS_CORRECTION: f32 = 1.5;

  /// Factor that `FTreeVisual::Render` applies to that correction under every deferred renderer.
  const DEFERRED_TREE_CORRECTION: f32 = 1.3333;

  pub fn new(
    visuals: &'a LevelVisualsChunk,
    shaders: Option<&'a LevelShadersChunk>,
    source: &'a LevelGeomSource<D>,
  ) -> Self {
    Self {
      source,
      surfaces: SectorSurfaceTable::of(shaders),
      visuals,
    }
  }

  /// Packs everything one sector reaches into one buffer, with only the attributes in `wanted`.
  pub fn pack(&self, sector: u32, composition: &LevelSectorComposition, wanted: SectorAttributes) -> SectorPackage {
    // A baked base coordinate is two shorts; trees, which store four, are packed as instances.
    let mut arrays: SectorVertexArrays = SectorVertexArrays::new(
      self.widen_attributes(composition).intersect(wanted),
      SectorVertexArrays::BAKED_UV_COMPONENTS,
    );
    let mut packed: BTreeMap<SectorVertexRange, u32> = BTreeMap::new();
    let mut sections: BTreeMap<u16, SectorSectionGathering> = BTreeMap::new();
    let mut gathered: BTreeMap<SectorInstanceKey, SectorInstanceGathering> = BTreeMap::new();
    let mut skipped: Vec<SectorSkip> = Vec::new();
    let (impostors, parents): (SectorImpostorArrays, BTreeMap<u32, u32>) =
      self.gather_impostors(composition, &mut skipped);

    for drawable in &composition.drawables {
      let Some((visual, container)) = Self::get_drawable(self.visuals, *drawable) else {
        continue;
      };

      // A visual with a placement is an instance: its mesh is packed once below for all its placements.
      if let Some(tree) = &visual.tree {
        // Every placement of a mesh uses the windows of the first one.
        let gathering: &mut SectorInstanceGathering =
          match gathered.entry(SectorInstanceKey::of(container, visual.header.shader_id)) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => match self.get_windows(visual) {
              Ok(windows) => entry.insert(SectorInstanceGathering {
                windows,
                ..SectorInstanceGathering::default()
              }),
              Err(error) => {
                skipped.push(Self::skip(*drawable, &error));

                continue;
              }
            },
          };

        gathering.drawables.push(*drawable);
        gathering.placements.push(convert_placement(&tree.transform));
        gathering.hemi.push(Self::get_tree_hemi(tree));
        gathering.impostors.push(
          parents
            .get(drawable)
            .map_or(SectorInstanceGroup::NO_IMPOSTOR, |index| (*index).cast_signed()),
        );

        continue;
      }

      // The indices of a progressive mesh hold all its windows. A section draws one range, so only the first window,
      // the finest, is baked.
      let packed_window: XrfResult<(VisualIndexWindow, u32)> = self.get_first_window(visual).and_then(|window| {
        let base: u32 = self.pack_range(container, &mut arrays, &mut packed)?;

        Ok((window.unwrap_or(VisualIndexWindow::whole(container.index_count)), base))
      });
      let (window, base): (VisualIndexWindow, u32) = match packed_window {
        Ok(packed) => packed,
        Err(error) => {
          skipped.push(Self::skip(*drawable, &error));

          continue;
        }
      };

      match SectorIndexRange::of(container).read_window::<D>(self.source, window, container.vertex_count, base) {
        Ok(indices) => {
          let gathering: &mut SectorSectionGathering = sections.entry(visual.header.shader_id).or_default();

          gathering.drawables.push(*drawable);
          gathering.runs.push(indices.len() as u32);
          gathering.indices.extend(indices);
        }
        Err(error) => skipped.push(Self::skip(*drawable, &error)),
      }
    }

    let gathering: SectorGathering = SectorGathering {
      arrays,
      impostors,
      instances: gathered,
      sections,
      skipped,
    };

    self.build(sector, gathering, wanted)
  }

  /// Gathers the impostors of the sector's `MT_LOD` visuals, grouped by surface, and the impostor index of each tree
  /// they cover.
  ///
  /// A visual whose impostor cannot be read is skipped, and its trees get no impostor.
  fn gather_impostors(
    &self,
    composition: &LevelSectorComposition,
    skipped: &mut Vec<SectorSkip>,
  ) -> (SectorImpostorArrays, BTreeMap<u32, u32>) {
    let mut lods: Vec<(u16, u32, &LevelVisual, &OgfLodDefinitionChunk)> = Vec::new();

    for index in &composition.hierarchies {
      let Some(visual) = self.visuals.visuals.get(*index as usize) else {
        continue;
      };

      match &visual.lod {
        Some(Ok(definition)) => lods.push((visual.header.shader_id, *index, visual, definition)),
        Some(Err(error)) => skipped.push(Self::skip(*index, &Self::unreadable("impostor", error))),
        None => {}
      }
    }

    let mut arrays: SectorImpostorArrays = SectorImpostorArrays::default();
    let mut parents: BTreeMap<u32, u32> = BTreeMap::new();

    lods.sort_unstable_by_key(|(shader_id, index, _, _)| (*shader_id, *index));

    for (_, _, visual, definition) in lods {
      for child in &visual.children {
        parents.insert(*child, arrays.len());
      }

      arrays.push(visual, definition, &self.surfaces);
    }

    (arrays, parents)
  }

  /// Returns the attributes that any declaration of the sector carries.
  fn widen_attributes(&self, composition: &LevelSectorComposition) -> SectorAttributes {
    let mut attributes: SectorAttributes = SectorAttributes::default();

    for drawable in &composition.drawables {
      let Some((_, container)) = Self::get_drawable(self.visuals, *drawable) else {
        continue;
      };

      let Some(declared) = self
        .source
        .get_file()
        .vertex_buffers
        .get(container.vertex_buffer_id as usize)
      else {
        continue;
      };

      if let Ok(layout) = LevelVertexLayout::of(declared) {
        attributes.widen(&layout);
      }
    }

    attributes
  }

  /// Returns a drawable of the level with its geometry container, or `None` when it has none.
  fn get_drawable(
    visuals: &'a LevelVisualsChunk,
    drawable: u32,
  ) -> Option<(&'a LevelVisual, &'a OgfGeometryContainerChunk)> {
    let visual: &'a LevelVisual = visuals.visuals.get(drawable as usize)?;

    visual.geometry.as_ref().map(|container| (visual, container))
  }

  /// Packs the vertex range of a drawable unless it is already packed, and returns its first vertex.
  fn pack_range(
    &self,
    container: &OgfGeometryContainerChunk,
    arrays: &mut SectorVertexArrays,
    packed: &mut BTreeMap<SectorVertexRange, u32>,
  ) -> XrfResult<u32> {
    let range: SectorVertexRange = SectorVertexRange::of(container);

    if let Some(base) = packed.get(&range) {
      return Ok(*base);
    }

    let payload: LevelVertexPayload = self.source.read_vertex_payload(
      container.vertex_buffer_id,
      container.vertex_base,
      container.vertex_count,
    )?;
    let base: u32 = arrays.get_vertex_count();

    arrays.push(&payload)?;
    packed.insert(range, base);

    Ok(base)
  }

  /// Writes the arrays and the grouped indices into one buffer with its description.
  fn build(&self, sector: u32, gathering: SectorGathering, wanted: SectorAttributes) -> SectorPackage {
    let SectorGathering {
      arrays,
      sections: gathered_sections,
      instances: gathered,
      impostors,
      mut skipped,
    } = gathering;
    let mut builder: VisualBufferBuilder = VisualBufferBuilder::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut runs: Vec<(u32, Vec<(u32, u32)>)> = Vec::new();
    let mut sections: Vec<SectorSection> = Vec::new();

    for (shader_id, gathering) in gathered_sections {
      let start: u32 = indices.len() as u32;

      runs.push((start, gathering.drawables.iter().copied().zip(gathering.runs).collect()));
      sections.push(SectorSection {
        bounds: arrays.get_indexed_bounds(&gathering.indices),
        draw: VisualDrawRange {
          count: gathering.indices.len() as u32,
          start,
        },
        drawables: gathering.drawables,
        surface: self.surfaces.get(shader_id),
      });

      indices.extend(gathering.indices);
    }

    let mut clusters: VisualClusterTable = VisualClusterTable::default();

    // Clusters are cut per drawable, so none spans two of them.
    for (start, drawables) in runs {
      let mut at: u32 = start;

      for (drawable, count) in drawables {
        clusters.push_run(&indices, arrays.get_positions(), at, count, drawable);
        at += count;
      }
    }

    let bounds: Option<VisualBounds> = arrays.get_bounds();
    let geometry: SectorGeometry = arrays.write_into(&indices, &clusters, &mut builder);
    let instances: Vec<SectorInstanceGroup> = self.pack_instances(gathered, wanted, &mut builder, &mut skipped);
    let impostors = impostors.write_into(&mut builder);

    SectorPackage {
      description: SectorDescription {
        bounds,
        buffer_length: builder.length(),
        geometry,
        impostors,
        instances,
        sections,
        sector,
        skipped,
      },
      buffer: builder.into_buffer(),
    }
  }

  /// Packs each gathered mesh once, with its placements.
  fn pack_instances(
    &self,
    gathered: BTreeMap<SectorInstanceKey, SectorInstanceGathering>,
    wanted: SectorAttributes,
    builder: &mut VisualBufferBuilder,
    skipped: &mut Vec<SectorSkip>,
  ) -> Vec<SectorInstanceGroup> {
    let mut instances: Vec<SectorInstanceGroup> = Vec::new();

    for (key, gathering) in gathered {
      match self.pack_instance(key, &gathering, wanted, builder) {
        Ok(group) => instances.push(group),
        Err(error) => Self::skip_all(&gathering, &error, skipped),
      }
    }

    instances
  }

  /// Packs one mesh, in its own space and declaration, with its placements.
  ///
  /// # Errors
  ///
  /// Returns an error when the mesh cannot be read, which leaves every instance of it undrawable.
  fn pack_instance(
    &self,
    key: SectorInstanceKey,
    gathering: &SectorInstanceGathering,
    wanted: SectorAttributes,
    builder: &mut VisualBufferBuilder,
  ) -> XrfResult<SectorInstanceGroup> {
    let payload: LevelVertexPayload =
      self
        .source
        .read_vertex_payload(key.vertices.buffer, key.vertices.base, key.vertices.count)?;
    let mut arrays: SectorVertexArrays = SectorVertexArrays::new(
      SectorAttributes::of(payload.get_layout()).intersect(wanted),
      SectorVertexArrays::uv_components_of(payload.get_layout()),
    );

    // The mesh stays in its own space; the instance transforms place it.
    arrays.push(&payload)?;

    let (window, progressive): (VisualIndexWindow, Option<SectorProgressive>) =
      Self::get_instance_detail(key.indices.count, gathering.windows.as_deref())?;
    // The mesh is packed alone, so its indices start at 0.
    let indices: Vec<u32> = key
      .indices
      .read_window::<D>(self.source, window, key.vertices.count, 0)?;

    let mut table: VisualClusterTable = VisualClusterTable::default();
    // An instance draws the window of its band, or the whole mesh. Band 0 is the finest.
    let whole: [VisualDrawRange; 1] = [VisualDrawRange {
      count: indices.len() as u32,
      start: 0,
    }];
    let runs: &[VisualDrawRange] = progressive
      .as_ref()
      .map_or(&whole, |progressive| progressive.bands.as_slice());

    for run in runs {
      table.push_run(
        &indices,
        arrays.get_positions(),
        run.start,
        run.count,
        VisualClusters::NO_DRAWABLE,
      );
    }

    let transforms: Vec<f32> = gathering
      .placements
      .iter()
      .flat_map(|placement| placement.values)
      .collect();

    let hemi: Vec<f32> = gathering.hemi.iter().flatten().copied().collect();
    let impostors: Option<VisualSection> = gathering
      .impostors
      .iter()
      .any(|impostor| *impostor != SectorInstanceGroup::NO_IMPOSTOR)
      .then(|| builder.push_i32_section(&gathering.impostors));

    Ok(SectorInstanceGroup {
      drawables: gathering.drawables.clone(),
      geometry: arrays.write_into(&indices, &table, builder),
      hemi: builder.push_f32_section(&hemi),
      impostors,
      instance_count: gathering.placements.len() as u32,
      progressive,
      surface: self.surfaces.get(key.shader_id),
      transforms: builder.push_f32_section(&transforms),
    })
  }

  /// Returns the slide windows of a progressive visual, finest first, or `None` for a visual with one detail level.
  ///
  /// # Errors
  ///
  /// Returns an error when the windows cannot be read, the level lacks their table, or there is no window.
  fn get_windows(&self, visual: &LevelVisual) -> XrfResult<Option<Vec<VisualIndexWindow>>> {
    Ok(visual.get_windows(self.source.get_file())?.map(|windows| {
      windows
        .iter()
        .map(|window| VisualIndexWindow::of_triangles(window.offset, window.triangles))
        .collect()
    }))
  }

  /// Returns the first window of a progressive visual, its finest, without collecting the rest.
  ///
  /// # Errors
  ///
  /// Returns an error in the same cases as [`Self::get_windows`].
  fn get_first_window(&self, visual: &LevelVisual) -> XrfResult<Option<VisualIndexWindow>> {
    Ok(
      visual
        .get_full_detail_window(self.source.get_file())?
        .map(|window| VisualIndexWindow::of_triangles(window.offset, window.triangles)),
    )
  }

  /// Returns the part of a tree mesh's indices to pack, and its detail bands.
  ///
  /// With several windows it is all the indices, with bands; with one window, that window; without windows, all the
  /// indices.
  ///
  /// # Errors
  ///
  /// Returns an error when a window reaches past the mesh's indices or does not start on a triangle.
  fn get_instance_detail(
    index_count: u32,
    windows: Option<&[VisualIndexWindow]>,
  ) -> XrfResult<(VisualIndexWindow, Option<SectorProgressive>)> {
    let whole: VisualIndexWindow = VisualIndexWindow::whole(index_count);

    let Some(windows) = windows else {
      return Ok((whole, None));
    };

    for window in windows {
      window.check(index_count)?;
    }

    if windows.len() == 1 {
      return Ok((windows[0], None));
    }

    let count: u32 = windows.len() as u32;
    let bands: u32 = count.min(SectorProgressive::MAX_BANDS);

    Ok((
      whole,
      Some(SectorProgressive {
        bands: (0..bands)
          .map(|band| {
            let window: VisualIndexWindow = windows[SectorProgressive::get_band_window(band, bands, count) as usize];

            VisualDrawRange {
              count: window.count,
              start: window.offset,
            }
          })
          .collect(),
        windows: count,
      }),
    ))
  }

  /// Returns the scale and the offset of a tree's hemisphere byte, as `FTreeVisual` binds them in `c_scale.w` and
  /// `c_bias.w`.
  fn get_tree_hemi(tree: &OgfTreeDefinitionChunk) -> [f32; 2] {
    let correction: f32 =
      Self::TREE_SCALE_BIAS_CORRECTION * Self::DEFERRED_TREE_CORRECTION * OgfTreeDefinitionChunk::COLOR_SCALE;

    [tree.scale.hemi * correction, tree.bias.hemi * correction]
  }

  /// Records every instance of an unreadable mesh as skipped.
  fn skip_all(gathering: &SectorInstanceGathering, error: &XrfError, skipped: &mut Vec<SectorSkip>) {
    for drawable in &gathering.drawables {
      skipped.push(Self::skip(*drawable, error));
    }
  }

  /// Creates the error for a part of a visual that could not be read.
  fn unreadable(part: &str, error: &XrfError) -> XrfError {
    XrfError::invalid(format!("carries {part} that could not be read: {error}"))
  }

  /// Creates the skip record of a drawable, graded by whether the reader supports its storage form.
  fn skip(drawable: u32, error: &XrfError) -> SectorSkip {
    SectorSkip {
      cause: match error {
        XrfError::Unsupported { .. } => VisualSkipCause::Unsupported,
        _ => VisualSkipCause::Malformed,
      },
      drawable,
      reason: error.to_string(),
    }
  }
}
