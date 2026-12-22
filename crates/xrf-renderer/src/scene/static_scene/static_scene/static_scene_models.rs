use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Mat4, UVec4};
use xrf_renderer_contract::{RenderModel, StaticLayout, StaticModel, StaticObjectHemisphere};
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::draw::slot::static_slot::StaticSlot;
use crate::scene::static_scene::draw::slot::static_slot_draw::StaticSlotDraw;
use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::slot::static_written_slot::StaticWrittenSlot;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;
use crate::scene::static_scene::geometry::static_geometry_base::StaticGeometryBase;
use crate::scene::static_scene::geometry::static_geometry_source::StaticGeometrySource;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::model::static_model_proxy::StaticModelProxy;
use crate::scene::static_scene::item::model::static_model_skin::StaticModelSkin;
use crate::scene::static_scene::item::model::static_model_slot::StaticModelSlot;
use crate::scene::static_scene::item::static_item_context::StaticItemContext;
use crate::scene::static_scene::item::static_scene_writer::StaticSceneWriter;
use crate::scene::static_scene::static_scene::{MODEL_ROW_CLUSTERS, StaticScene};
use crate::scene::static_scene::surface::build::static_surface_ask::StaticSurfaceAsk;
use crate::scene::static_scene::surface::static_surface_key::StaticSurfaceKey;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::static_scene::trace::static_trace_density::StaticTraceDensity;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

impl StaticScene {
  /// Puts a spawned model into the scene at the handle its poster allocated: its geometry once and a slot a part, which
  /// each object standing as it adds a row of.
  ///
  /// # Errors
  ///
  /// Returns an error for a handle that holds a model already, or when a buffer would outgrow what the device allows;
  /// none of it stands in the scene, though the surfaces it put and the texture slots they asked for stay.
  pub(crate) fn add_model(
    &mut self,
    context: &mut StaticItemContext<'_>,
    handle: ProxyHandle<RenderModel>,
    model: &StaticModel,
  ) -> XrfResult {
    if self.models.is_held(handle) {
      return Err(XrfError::invalid(format!(
        "Model posted at {handle:?}, which holds one already"
      )));
    }

    let mut writer: StaticSceneWriter<'_> = StaticSceneWriter::default();
    let base: StaticGeometryBase = writer.put_geometry(
      StaticLayout::Model,
      StaticGeometrySource::Host {
        words: &model.words,
        indices: &model.indices,
      },
    );
    let vertex_count: u32 = (model.words.len() / StaticLayout::STRIDE as usize) as u32;
    let mut slots: Vec<StaticModelSlot> = Vec::new();
    // The translucent parts' clusters, strictly sorted or not, which each object lists to be drawn sorted.
    let mut sorted: Vec<StaticClusterRun> = Vec::new();
    let mut sight: StaticSight = StaticSight::default();

    for part in &model.parts {
      let key: StaticSurfaceKey = StaticSurfaceKey::Model {
        shader: part.surface.shader_name.clone(),
        texture: part.surface.texture_name.clone(),
      };
      let Some(StaticSurfaceUse {
        surface,
        class,
        material_type,
        passes,
        ..
      }) = self.surfaces.resolve(
        &mut writer,
        StaticSurfaceAsk {
          key,
          surface: &part.surface,
          descriptor: part.descriptor.as_ref(),
        },
        context.textures,
        context.source,
      )
      else {
        continue;
      };
      let batch: StaticBatch = StaticBatch::new(StaticLayout::Model, class, material_type);

      if class.is_deferred() && model.skin.is_none() {
        let is_cut_out: bool = class == StaticClass::CutOut;
        let densities: Vec<u32> = if is_cut_out {
          StaticTraceDensity::measure(
            StaticLayout::Model,
            &model.words,
            &model.indices[part.indices.start as usize..part.indices.end as usize],
          )
        } else {
          Vec::new()
        };
        let traced: StaticTraceGeometry = writer.put_densities(
          StaticTraceGeometry {
            layout: StaticLayout::Model,
            first_index: base.index_start + part.indices.start,
            index_count: part.indices.len() as u32,
            vertex_start: base.vertex_start,
            vertex_count,
            surface,
            is_cut_out,
            is_foliage: false,
            first_density: 0,
          },
          &densities,
        );

        writer.trace_geometries.push(traced);
      }

      // A row's clusters are culled one after another by one thread, so a large part is cut into several slots.
      for clusters in part.clusters.chunks(MODEL_ROW_CLUSTERS) {
        let written: StaticWrittenSlot = writer.put_slot(
          &base,
          clusters.to_vec(),
          StaticSlotDraw {
            kind: StaticSlot::LISTED,
            batch,
            surface,
            passes,
          },
          StaticSlotInfo {
            sector: StaticSlotInfo::NO_SECTOR,
            shader_id: part.surface.shader_id,
            mesh: None,
            first_place: 0,
          },
        );

        // A model's translucent parts are drawn only from this list, the strictly sorted ones as much as the rest,
        // which the translucency pass leaves to it rather than drawing in the cull's order.
        if class.is_translucent() {
          sorted.push(written.clusters);
        }

        sight |= StaticSight::of(class, passes);

        slots.push(StaticModelSlot {
          slot: written.slot,
          clusters: written.clusters.count,
          batch,
          passes,
        });
      }
    }

    if let Some(skin) = &model.skin {
      writer.skins.extend_from_slice(&skin.links);
    }

    self
      .surfaces
      .put(context.device, context.queue, context.encoder, &writer);

    let spans: StaticSpans = self.geometry.allocate(context.device, context.queue, &writer)?;
    let first_slot: u32 = StaticSpans::get_offset(spans.slots.as_ref());
    let first_cluster: u32 = StaticSpans::get_offset(spans.clusters.as_ref());

    writer.relocate(&spans);
    self.geometry.write(&spans, &writer);
    self.note_change(Self::NOWHERE, !writer.trace_geometries.is_empty());

    self.models.insert(
      handle,
      StaticModelProxy {
        slots: slots
          .into_iter()
          .map(|it| StaticModelSlot {
            slot: first_slot + it.slot,
            ..it
          })
          .collect(),
        sorted: sorted
          .into_iter()
          .map(|run| StaticClusterRun {
            first: first_cluster + run.first,
            ..run
          })
          .collect(),
        sight,
        slot_infos: writer.slot_infos,
        cluster_slots: writer.cluster_slots,
        sphere: model.sphere,
        bounds: model.bounds,
        vertex_start: StaticSpans::get_offset(spans.words[StaticLayout::Model.get_index()].as_ref())
          + base.vertex_start,
        skin: model.skin.as_ref().map(|skin| StaticModelSkin {
          first_link: StaticSpans::get_offset(spans.skins.as_ref()),
          bones: skin.bones,
        }),
        trace_geometries: writer.trace_geometries,
        spans,
      },
    );

    Ok(())
  }

  /// Takes a model out of the scene with every object standing as it, its ranges cleared and freed; false for one
  /// already gone.
  pub(crate) fn remove_model(&mut self, handle: ProxyHandle<RenderModel>) -> bool {
    if !self.models.contains(handle) {
      return false;
    }

    for object in self.objects.list_standing(handle) {
      self.remove_object(object);
    }

    self.note_change(Self::NOWHERE, self.is_model_traced(handle));

    if let Some(model) = self.models.remove(handle) {
      self.geometry.release(model.spans);
    }

    true
  }

  /// The largest scale a matrix stands anything at, which a sphere it moves grows by.
  pub(super) fn get_scale(matrix: &Mat4) -> f32 {
    [matrix.x_axis, matrix.y_axis, matrix.z_axis]
      .iter()
      .map(|axis| axis.truncate().length())
      .fold(0.0, f32::max)
  }

  /// A spawned object's lighting as a place holds it: each cube face a byte, `+x +y +z -x` in `x`, `-y -z` in `y`, the
  /// sky share's bits in `z`, and `w` marking it.
  pub(super) fn pack_cube(StaticObjectHemisphere { cube, sky }: StaticObjectHemisphere) -> UVec4 {
    let bytes: [u32; 6] = cube.map(|face| (face.clamp(0.0, 1.0) * 255.0).round() as u32);

    UVec4::new(
      bytes[0] | (bytes[1] << 8) | (bytes[2] << 16) | (bytes[3] << 24),
      bytes[4] | (bytes[5] << 8),
      sky.to_bits(),
      1,
    )
  }
}
