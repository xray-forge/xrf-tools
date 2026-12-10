use xrf_collections::HashSet;
use xrf_math::glam::Mat4;
use xrf_renderer_core::{AccelerationStructureBinding, ProxyHandle};

use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::static_scene::trace::static_trace::trace_listing::TraceListing;
use crate::scene::static_scene::trace::static_trace::trace_pending_build::TracePendingBuild;
use crate::scene::static_scene::trace::static_trace::trace_sector::TraceSector;
use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;
use crate::scene::static_scene::trace::static_trace_instance::StaticTraceInstance;
use crate::scene::static_scene::trace::static_trace_record::StaticTraceRecord;

impl StaticTrace {
  /// Builds the structures not built yet and the top level over every one, and keeps what it was built over.
  pub(super) fn build(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: &mut wgpu::CommandEncoder,
    statics: &StaticScene,
  ) {
    let sectors: Vec<(u32, &[StaticTraceGeometry], &[StaticTraceGroup])> = statics
      .list_trace_sectors()
      .filter(|(_, sections, groups)| !sections.is_empty() || !groups.is_empty())
      .collect();
    let objects: Vec<(ProxyHandle<StaticModelProxy>, u32, &Mat4)> = statics.list_trace_objects().collect();
    let movable: Vec<(ProxyHandle<StaticModelProxy>, u32, &Mat4)> = statics.list_traced_movable().collect();
    let standing: HashSet<ProxyHandle<StaticModelProxy>> =
      objects.iter().chain(&movable).map(|(model, ..)| *model).collect();
    // Only the models an object stands as: one whose objects all left the scene takes no memory.
    let models: Vec<(ProxyHandle<StaticModelProxy>, &[StaticTraceGeometry])> = statics
      .list_trace_models()
      .filter(|(model, _)| standing.contains(model))
      .collect();

    self
      .sectors
      .retain(|sector, _| sectors.iter().any(|(present, ..)| present == sector));
    self.models.retain(|model, _| standing.contains(model));

    let pending: Vec<TracePendingBuild<'_>> = self.create_structures(device, &sectors, &models);
    let TraceListing {
      table,
      records,
      instances,
      swaying,
      movable_instances,
    } = TraceListing::list(&sectors, &models, &objects, &movable);

    self.write_tables(device, queue, &table, &records);

    if instances.len() > self.tlas.get().len() {
      self.tlas = Self::create_tlas(device, (instances.len() as u32).next_power_of_two());
      self.key = AccelerationStructureBinding::next_key();
    }

    let entries: Vec<wgpu::BlasBuildEntry<'_>> = pending
      .iter()
      .map(|build| wgpu::BlasBuildEntry {
        blas: Self::find_blas(&self.sectors, &self.models, build.structure),
        geometry: wgpu::BlasGeometries::TriangleGeometries(
          build
            .geometries
            .iter()
            .zip(&build.sizes)
            .map(|(geometry, size)| wgpu::BlasTriangleGeometry {
              size,
              // Each vertex's position is its first three words, so the arena is read in place.
              vertex_buffer: statics.geometry.words[geometry.layout.get_index()].get_buffer(),
              first_vertex: geometry.vertex_start,
              vertex_stride: u64::from(StaticLayout::STRIDE) * 4,
              index_buffer: Some(statics.geometry.indices.get_buffer()),
              first_index: Some(geometry.first_index),
              transform_buffer: None,
              transform_buffer_offset: None,
            })
            .collect(),
        ),
      })
      .collect();

    for index in 0..self.tlas.get().len() {
      self.tlas[index] = instances.get(index).map(|(structure, transform)| {
        let blas: &wgpu::Blas = Self::find_blas(&self.sectors, &self.models, *structure);

        Self::create_instance(blas, *transform, index as u32)
      });
    }

    if instances.is_empty() {
      self.tlas[0] = Some(Self::create_placeholder_instance(&self.placeholder));
    }

    encoder.build_acceleration_structures(entries.iter(), std::iter::once(&self.tlas));

    self.built_instances = instances;
    self.movable_instances = movable_instances;
    self.built_over = (
      sectors.iter().map(|(sector, ..)| *sector).collect(),
      objects.iter().chain(&movable).map(|(_, place, _)| *place).collect(),
    );
    self.swaying = swaying;
    self.version += 1;

    log::debug!(
      "Static trace: {} structures built; {} sectors, {} models, {} instances, {} records",
      entries.len(),
      sectors.len(),
      models.len(),
      self.built_instances.len(),
      records.len()
    );
  }

  /// Makes the structures of each sector new or moved and each model new since the last build, and lists what each is
  /// built over.
  fn create_structures<'s>(
    &mut self,
    device: &wgpu::Device,
    sectors: &[(u32, &'s [StaticTraceGeometry], &'s [StaticTraceGroup])],
    models: &[(ProxyHandle<StaticModelProxy>, &'s [StaticTraceGeometry])],
  ) -> Vec<TracePendingBuild<'s>> {
    let mut pending: Vec<TracePendingBuild<'s>> = Vec::new();
    let mut create = |structure: TraceStructure, geometries: &'s [StaticTraceGeometry]| -> wgpu::Blas {
      let sizes: Vec<wgpu::BlasTriangleGeometrySizeDescriptor> =
        geometries.iter().map(StaticTraceGeometry::get_size).collect();
      let blas: wgpu::Blas = device.create_blas(
        &wgpu::CreateBlasDescriptor {
          label: Some("static trace geometry"),
          flags: wgpu::AccelerationStructureFlags::PREFER_FAST_TRACE,
          update_mode: wgpu::AccelerationStructureUpdateMode::Build,
        },
        wgpu::BlasGeometrySizeDescriptors::Triangles {
          descriptors: sizes.clone(),
        },
      );

      pending.push(TracePendingBuild {
        structure,
        geometries,
        sizes,
      });

      blas
    };

    for (sector, sections, groups) in sectors {
      let first_index: u32 = sections
        .first()
        .or(groups.first().map(|group| &group.geometry))
        .map_or(0, |geometry| geometry.first_index);

      if self
        .sectors
        .get(sector)
        .is_some_and(|built| built.first_index == first_index)
      {
        continue;
      }

      let baked: Option<wgpu::Blas> = (!sections.is_empty()).then(|| create(TraceStructure::Baked(*sector), sections));
      let groups: Vec<wgpu::Blas> = groups
        .iter()
        .enumerate()
        .map(|(index, group)| {
          create(
            TraceStructure::Group(*sector, index),
            std::slice::from_ref(&group.geometry),
          )
        })
        .collect();

      self.sectors.insert(
        *sector,
        TraceSector {
          baked,
          groups,
          first_index,
        },
      );
    }

    // A model's geometry never moves in its arena while it stays in the scene: one put in again comes by a new handle.
    for (model, geometries) in models {
      if !self.models.contains_key(model) {
        let blas: wgpu::Blas = create(TraceStructure::Model(*model), geometries);

        self.models.insert(*model, blas);
      }
    }

    pending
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
