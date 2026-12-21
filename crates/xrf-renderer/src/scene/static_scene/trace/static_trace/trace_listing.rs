use xrf_collections::HashMap;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderModel, StaticLayout};
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::trace::static_trace::StaticTrace;
use crate::scene::static_scene::trace::static_trace::trace_inputs::TraceInputs;
use crate::scene::static_scene::trace::static_trace::trace_structure::TraceStructure;
use crate::scene::static_scene::trace::static_trace::trace_tlas_instance::TraceTlasInstance;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;
use crate::scene::static_scene::trace::static_trace_instance::StaticTraceInstance;
use crate::scene::static_scene::trace::static_trace_record::StaticTraceRecord;
use crate::scene::static_scene::trace::static_trace_sector::StaticTraceSector;
use crate::scene::static_scene::trace::static_trace_swaying::StaticTraceSwaying;

/// Build listing: instance table, records, top-level instances, tree instances, and
/// movable object entries.
pub(super) struct TraceListing {
  pub(super) table: Vec<StaticTraceInstance>,
  pub(super) records: Vec<StaticTraceRecord>,
  pub(super) instances: Vec<TraceTlasInstance>,
  pub(super) swaying: Vec<StaticTraceSwaying>,
  pub(super) movable_instances: HashMap<u32, u32>,
}

impl TraceListing {
  /// Lists the instance table, records and top-level instances of `inputs` in one order, so an instance's custom index
  /// is its table position, leaving out what stands on a structure `is_built` says is not built yet. Model records are
  /// listed once and shared; tree instances and trailing movable entries, which no top-level instance names, are listed
  /// too.
  pub(super) fn list(inputs: &TraceInputs<'_>, is_built: impl Fn(TraceStructure) -> bool) -> Self {
    let TraceInputs {
      sectors,
      models,
      objects,
      movable,
      ..
    } = inputs;
    let mut table: Vec<StaticTraceInstance> = Vec::new();
    let mut records: Vec<StaticTraceRecord> = Vec::new();
    let mut instances: Vec<TraceTlasInstance> = Vec::new();
    let mut swaying: Vec<StaticTraceSwaying> = Vec::new();

    for &StaticTraceSector {
      sector,
      sections,
      groups,
    } in sectors
    {
      if !sections.is_empty() && is_built(TraceStructure::Baked(sector)) {
        table.push(StaticTraceInstance::new(
          records.len() as u32,
          StaticTrace::ORIGIN_PLACE,
          &StaticTrace::IDENTITY,
        ));
        instances.push(TraceTlasInstance {
          structure: TraceStructure::Baked(sector),
          transform: StaticTrace::IDENTITY,
          mask: StaticTrace::SOLID_MASK,
        });
        records.extend(sections.iter().map(StaticTraceRecord::from));
      }

      for (index, group) in groups.iter().enumerate() {
        if !is_built(TraceStructure::Group(sector, index)) {
          continue;
        }

        let first_record: u32 = records.len() as u32;

        records.push(StaticTraceRecord::from(&group.geometry));

        for (offset, transform) in group.transforms.iter().enumerate() {
          let place: u32 = group.first_place + offset as u32;

          if group.geometry.layout == StaticLayout::Tree {
            swaying.push(StaticTraceSwaying {
              index: instances.len() as u32,
              place,
              position: Vec3::new(transform[3], transform[7], transform[11]),
              transform: *transform,
              geometry: group.geometry,
            });
          }

          table.push(StaticTraceInstance::new(first_record, place, transform));
          instances.push(TraceTlasInstance {
            structure: TraceStructure::Group(sector, index),
            transform: *transform,
            mask: group.geometry.get_mask(),
          });
        }
      }
    }

    let mut first_records: HashMap<ProxyHandle<RenderModel>, u32> = HashMap::with_capacity(models.len());

    for model in models
      .iter()
      .filter(|model| is_built(TraceStructure::Model(model.model)))
    {
      first_records.insert(model.model, records.len() as u32);
      records.extend(model.geometries.iter().map(StaticTraceRecord::from));
    }

    for object in objects
      .iter()
      .filter(|object| first_records.contains_key(&object.model))
    {
      let transform: [f32; 12] = StaticTraceGroup::pack_transform(object.transform);

      table.push(StaticTraceInstance::new(
        first_records[&object.model],
        object.place,
        &transform,
      ));
      instances.push(TraceTlasInstance {
        structure: TraceStructure::Model(object.model),
        transform,
        mask: StaticTrace::SOLID_MASK,
      });
    }

    // A movable object's entry is read by the instance a view stands for it, its transform's scale its own however its
    // transform is updated.
    let mut listed: HashMap<u32, u32> = HashMap::with_capacity(movable.len());

    for object in movable
      .iter()
      .filter(|object| first_records.contains_key(&object.model))
    {
      listed.insert(object.place, table.len() as u32);
      table.push(StaticTraceInstance::new(
        first_records[&object.model],
        object.place,
        &StaticTraceGroup::pack_transform(object.transform),
      ));
    }

    Self {
      table,
      records,
      instances,
      swaying,
      movable_instances: listed,
    }
  }
}
