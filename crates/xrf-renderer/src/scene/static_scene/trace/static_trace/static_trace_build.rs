use xrf_collections::{HashMap, HashSet};
use xrf_renderer_contract::{RenderModel, StaticLayout};
use xrf_renderer_core::ProxyHandle;

use crate::frame::frame_encoder::FrameEncoder;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::static_scene::trace::static_trace::trace_blas::TraceBlas;
use crate::scene::static_scene::trace::static_trace::trace_inputs::TraceInputs;
use crate::scene::static_scene::trace::static_trace::trace_listing::TraceListing;
use crate::scene::static_scene::trace::static_trace::trace_pending_build::TracePendingBuild;
use crate::scene::static_scene::trace::static_trace::trace_sector::TraceSector;
use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_instance::StaticTraceInstance;
use crate::scene::static_scene::trace::static_trace_model::StaticTraceModel;
use crate::scene::static_scene::trace::static_trace_record::StaticTraceRecord;
use crate::scene::static_scene::trace::static_trace_sector::StaticTraceSector;

impl StaticTrace {
  /// Lets go of the structures whose geometry left the scene, and makes those of each sector new or moved and each
  /// model new, queued to be built.
  pub(super) fn refresh(&mut self, device: &wgpu::Device, inputs: &TraceInputs<'_>) {
    let present: HashSet<u32> = inputs.sectors.iter().map(|sector| sector.sector).collect();
    let posted: HashSet<ProxyHandle<RenderModel>> = inputs.models.iter().map(|model| model.model).collect();

    self.sectors.retain(|sector, _| present.contains(sector));
    self.models.retain(|model, _| posted.contains(model));

    for &StaticTraceSector {
      sector,
      sections,
      groups,
    } in &inputs.sectors
    {
      let first_index: u32 = sections
        .first()
        .or(groups.first().map(|group| &group.geometry))
        .map_or(0, |geometry| geometry.first_index);

      if self
        .sectors
        .get(&sector)
        .is_some_and(|built| built.first_index == first_index)
      {
        continue;
      }

      let baked: Option<TraceBlas> = (!sections.is_empty()).then(|| {
        self.unbuilt.push_back(TraceStructure::Baked(sector));

        Self::create_blas(device, sections)
      });
      let groups: Vec<TraceBlas> = groups
        .iter()
        .enumerate()
        .map(|(index, group)| {
          self.unbuilt.push_back(TraceStructure::Group(sector, index));

          Self::create_blas(device, std::slice::from_ref(&group.geometry))
        })
        .collect();

      self.sectors.insert(
        sector,
        TraceSector {
          baked,
          groups,
          first_index,
        },
      );
    }

    // A model's geometry never moves in its arena while it stays in the scene: one put in again comes by a new handle.
    for &StaticTraceModel { model, geometries } in &inputs.models {
      if !self.models.contains_key(&model) {
        self.unbuilt.push_back(TraceStructure::Model(model));
        self.models.insert(model, Self::create_blas(device, geometries));
      }
    }
  }

  /// The triangles of the queued structures not built yet, whose geometry is still in the scene.
  pub(super) fn count_unbuilt_triangles(&self) -> u64 {
    self
      .unbuilt
      .iter()
      .filter_map(|structure| Self::find(&self.sectors, &self.models, *structure))
      .filter(|blas| !blas.is_built)
      .map(|blas| blas.triangles)
      .sum()
  }

  /// Takes the queued structures in the order their geometry came in, until the next would spend more than
  /// `triangles`, the first one whatever it holds, so the largest is never held back, and marks them built: the build
  /// that follows encodes them ahead of the views' top levels that stand them. A queued structure whose geometry left, or
  /// that was built already, is passed over.
  pub(super) fn choose_structures<'s>(
    &mut self,
    inputs: &TraceInputs<'s>,
    triangles: u64,
  ) -> Vec<TracePendingBuild<'s>> {
    let sectors: HashMap<u32, StaticTraceSector<'s>> =
      inputs.sectors.iter().map(|sector| (sector.sector, *sector)).collect();
    let models: HashMap<ProxyHandle<RenderModel>, &[StaticTraceGeometry]> = inputs
      .models
      .iter()
      .map(|model| (model.model, model.geometries))
      .collect();
    let mut chosen: Vec<TracePendingBuild<'s>> = Vec::new();
    let mut spent: u64 = 0;

    while let Some(structure) = self.unbuilt.pop_front() {
      let geometries: Option<&'s [StaticTraceGeometry]> = match structure {
        TraceStructure::Baked(sector) => sectors.get(&sector).map(|sector| sector.sections),
        TraceStructure::Group(sector, index) => sectors
          .get(&sector)
          .and_then(|sector| sector.groups.get(index))
          .map(|group| std::slice::from_ref(&group.geometry)),
        TraceStructure::Model(model) => models.get(&model).copied(),
      };
      let Some(geometries) = geometries else {
        continue;
      };
      let Some(blas) = Self::find_mut(&mut self.sectors, &mut self.models, structure).filter(|blas| !blas.is_built)
      else {
        continue;
      };
      let cost: u64 = blas.triangles;

      if !chosen.is_empty() && spent + cost > triangles {
        self.unbuilt.push_front(structure);

        break;
      }

      blas.is_built = true;
      spent += cost;
      chosen.push(TracePendingBuild {
        structure,
        triangles: cost,
        geometries,
        sizes: geometries.iter().map(StaticTraceGeometry::get_size).collect(),
      });
    }

    self.structures_built += chosen.len() as u64;

    chosen
  }

  /// Lists the instances of every built structure, and writes the instance table and the records listed with them.
  pub(super) fn list_instances(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, inputs: &TraceInputs<'_>) {
    let TraceListing {
      table,
      records,
      instances,
      swaying,
      movable_instances,
    } = TraceListing::list(inputs, |structure| {
      Self::find(&self.sectors, &self.models, structure).is_some_and(|blas| blas.is_built)
    });

    self.write_tables(device, queue, &table, &records);
    self.listed_instances = instances;
    self.movable_instances = movable_instances;
    self.swaying = swaying;
    self.version = Self::next_version();

    log::debug!(
      "Static trace: {} instances and {} records listed, {} structures built in all, {} queued",
      self.listed_instances.len(),
      records.len(),
      self.structures_built,
      self.unbuilt.len()
    );
  }

  /// Builds the `chosen` structures.
  pub(super) fn build(&self, encoder: &mut FrameEncoder, inputs: &TraceInputs<'_>, chosen: &[TracePendingBuild<'_>]) {
    let entries: Vec<wgpu::BlasBuildEntry<'_>> = chosen
      .iter()
      .map(|build| wgpu::BlasBuildEntry {
        blas: Self::find_blas(&self.sectors, &self.models, build.structure),
        update_mode: wgpu::AccelerationStructureUpdateMode::Build,
        geometry: wgpu::BlasGeometries::TriangleGeometries(
          build
            .geometries
            .iter()
            .zip(&build.sizes)
            .map(|(geometry, size)| wgpu::BlasTriangleGeometry {
              size,
              // Each vertex's position is its first three words, so the arena is read in place.
              vertex_buffer: inputs.geometry.words[geometry.layout.get_index()].get_buffer(),
              first_vertex: geometry.vertex_start,
              vertex_stride: u64::from(StaticLayout::STRIDE) * 4,
              index_buffer: Some(inputs.geometry.indices.get_buffer()),
              first_index: Some(geometry.first_index),
              transform_buffer: None,
              transform_buffer_offset: None,
            })
            .collect(),
        ),
      })
      .collect();

    encoder.build_acceleration_structures(entries.iter(), std::iter::empty());
  }

  /// A structure made over `geometries`, not built yet.
  fn create_blas(device: &wgpu::Device, geometries: &[StaticTraceGeometry]) -> TraceBlas {
    TraceBlas {
      triangles: geometries
        .iter()
        .map(|geometry| Self::count_triangles(&geometry.get_size()))
        .sum(),
      blas: device.create_blas(
        &wgpu::CreateBlasDescriptor {
          label: Some("static trace geometry"),
          flags: wgpu::AccelerationStructureFlags::PREFER_FAST_TRACE,
          update_mode: wgpu::AccelerationStructureUpdateMode::Build,
        },
        wgpu::BlasGeometrySizeDescriptors::Triangles {
          descriptors: geometries.iter().map(StaticTraceGeometry::get_size).collect(),
        },
      ),
      is_built: false,
    }
  }

  /// The triangles a geometry of this size holds, which a build's cost goes by.
  fn count_triangles(size: &wgpu::BlasTriangleGeometrySizeDescriptor) -> u64 {
    u64::from(size.index_count.unwrap_or(size.vertex_count) / 3)
  }

  /// Writes the instance table and the records, each buffer made again larger where outgrown.
  fn write_tables(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    table: &[StaticTraceInstance],
    records: &[StaticTraceRecord],
  ) {
    if size_of_val(table) as u64 > self.instances.size() {
      self.instances = Self::create_table::<StaticTraceInstance>(
        device,
        "static trace instances",
        (table.len() as u64).next_power_of_two(),
      );
    }

    if size_of_val(records) as u64 > self.records.size() {
      self.records = Self::create_table::<StaticTraceRecord>(
        device,
        "static trace records",
        (records.len() as u64).next_power_of_two(),
      );
    }

    if !table.is_empty() {
      queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(table));
    }

    if !records.is_empty() {
      queue.write_buffer(&self.records, 0, bytemuck::cast_slice(records));
    }
  }
}
