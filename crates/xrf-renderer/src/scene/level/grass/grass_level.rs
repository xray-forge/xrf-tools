use std::sync::atomic::{AtomicU64, Ordering};

use xrf_collections::BTreeSet;
use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::{RenderGrassModel, RenderLevelGrass};
use xrf_renderer_core::BufferInit;

use crate::scene::level::grass::grass_model_record::GrassModelRecord;
use crate::scene::level::grass::grass_textures::GrassTextures;

/// Level's grass on the GPU, made once: the slot grid, the planted slots with their triangle bins, the dither, the
/// models with their vertices, and the buffers each frame counts and draws them by.
pub(crate) struct GrassLevel {
  /// Unique key among all grass levels made, so a view that planted another replants every slot.
  pub key: u64,
  /// Grid's size in slots, then the negated world slot of its first cell.
  pub grid: [i32; 4],
  pub model_count: u32,
  /// Reach of the largest tuft past the ground under it at a height of 1, in metres.
  pub tuft_reach: f32,
  /// Texture slots its models sample.
  pub texture_slots: BTreeSet<u32>,
  pub models: wgpu::Buffer,
  /// Planted slot of each grid cell, one past its index and 0 for an empty cell, then the planted slots' records.
  pub cells: wgpu::Buffer,
  pub slots: wgpu::Buffer,
  /// Triangle bin of each planted slot, the collision triangles they index, and the engine's dither.
  pub bins: wgpu::Buffer,
  pub triangles: wgpu::Buffer,
  pub dither: wgpu::Buffer,
  /// Average colour of each model and the share of its texture that is solid, written by the colour pass while the
  /// scene is traced.
  pub colours: wgpu::Buffer,
  pub positions: wgpu::Buffer,
  pub uvs: wgpu::Buffer,
  pub indices: wgpu::Buffer,
  /// Counts of the cull: each model's tufts, then their total, padded so a copy of four words can start at the total.
  pub counts: wgpu::Buffer,
  /// Fill position of each model's range while the items are sorted, and one indexed draw a model.
  pub cursors: wgpu::Buffer,
  pub args: wgpu::Buffer,
}

impl GrassLevel {
  /// Bytes an empty array is bound as: one model's record, the largest element of them.
  const EMPTY_BYTES: usize = size_of::<GrassModelRecord>();

  /// Bytes of one indexed indirect draw.
  pub(crate) const DRAW_BYTES: u64 = size_of::<wgpu::util::DrawIndexedIndirectArgs>() as u64;

  /// Creates the GPU's copy of `grass`, whose models sample `textures`.
  pub(crate) fn new(device: &wgpu::Device, grass: &RenderLevelGrass, textures: GrassTextures) -> Self {
    let storage = |label: &str, bytes: &[u8], usage: wgpu::BufferUsages| -> wgpu::Buffer {
      BufferInit::create(
        device,
        &wgpu::util::BufferInitDescriptor {
          label: Some(label),
          // A binding cannot be empty, so an empty array is bound as one element.
          contents: if bytes.is_empty() {
            &[0; Self::EMPTY_BYTES]
          } else {
            bytes
          },
          usage,
        },
      )
    };
    let read = wgpu::BufferUsages::STORAGE;
    let mut positions: Vec<Vec3> = Vec::new();
    let mut uvs: Vec<Vec2> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut records: Vec<GrassModelRecord> = Vec::new();

    for (index, (model, texture)) in grass.models.iter().zip(textures.models).enumerate() {
      let base: u32 = positions.len() as u32;
      let first_index: u32 = indices.len() as u32;

      // A model that names vertices it does not have draws nothing but keeps its index, which the slots name.
      if model.indices.iter().any(|it| *it as usize >= model.vertices.len()) {
        log::warn!("Grass model {index} ({}) is damaged and draws nothing", model.texture);
        records.push(GrassModelRecord::of(&RenderGrassModel::default(), texture, first_index));

        continue;
      }

      positions.extend(model.vertices.iter().map(|vertex| vertex.position));
      uvs.extend(model.vertices.iter().map(|vertex| vertex.uv));
      indices.extend(model.indices.iter().map(|it| it + base));
      records.push(GrassModelRecord::of(model, texture, first_index));
    }

    let model_count: u32 = records.len() as u32;
    let records_bytes: &[u8] = bytemuck::cast_slice(&records);
    let models: wgpu::Buffer = storage("grass models", records_bytes, read);
    let cells: wgpu::Buffer = storage("grass grid", bytemuck::cast_slice(&grass.cells), read);
    let slots: wgpu::Buffer = storage("grass slots", bytemuck::cast_slice(&grass.slots), read);
    let bins: wgpu::Buffer = storage("grass bins", bytemuck::cast_slice(&grass.slot_triangles), read);
    let triangles: wgpu::Buffer = storage("grass triangles", bytemuck::cast_slice(&grass.triangles), read);
    let dither: wgpu::Buffer = storage("grass dither", bytemuck::cast_slice(&Self::create_dither()), read);
    let counted = wgpu::BufferUsages::STORAGE;
    let counts: wgpu::Buffer = storage(
      "grass counts",
      &vec![0; (model_count as usize + 4) * 4],
      counted | wgpu::BufferUsages::COPY_SRC,
    );
    let cursors: wgpu::Buffer = storage("grass cursors", &vec![0; model_count.max(1) as usize * 4], counted);
    let args: wgpu::Buffer = storage(
      "grass draw arguments",
      &vec![0; (u64::from(model_count.max(1)) * Self::DRAW_BYTES) as usize],
      wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDIRECT,
    );
    // The draws read the arenas as vertices, and the cards' passes as storage (`GrassCards`).
    let vertex = wgpu::BufferUsages::VERTEX | read;

    Self {
      key: Self::next_key(),
      grid: [
        grass.size_x.cast_signed(),
        grass.size_z.cast_signed(),
        grass.offset_x,
        grass.offset_z,
      ],
      model_count,
      tuft_reach: records.iter().map(GrassModelRecord::get_reach).fold(0.0, f32::max),
      texture_slots: textures.slots,
      positions: storage("grass positions", bytemuck::cast_slice(&positions), vertex),
      uvs: storage("grass coordinates", bytemuck::cast_slice(&uvs), vertex),
      indices: storage(
        "grass indices",
        bytemuck::cast_slice(&indices),
        wgpu::BufferUsages::INDEX | read,
      ),
      models,
      cells,
      slots,
      bins,
      triangles,
      dither,
      colours: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("grass colours"),
        size: u64::from(model_count.max(1)) * 16,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
      }),
      counts,
      cursors,
      args,
    }
  }

  /// Returns a key no earlier grass level has.
  fn next_key() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);

    NEXT.fetch_add(1, Ordering::Relaxed)
  }

  /// Creates the engine's dither (`bwdithermap(2, dither)` over `magic4x4`), indexed `column * 16 + row` as the
  /// planting reads it: `dither[(x + shift_x) % 16][(z + shift_z) % 16]`.
  pub(crate) fn create_dither() -> [u32; 256] {
    const MAGIC: [[u32; 4]; 4] = [[0, 14, 3, 13], [11, 5, 8, 6], [12, 2, 15, 1], [7, 9, 4, 10]];
    // `N = 255 / (levels - 1)` for two levels, and `magicfact = (N - 1) / 16` in single precision, as in the engine.
    // The sum is in double precision, as its `16.` literal makes it.
    let factor: f64 = f64::from((255.0_f32 - 1.0) / 16.0);
    let mut dither: [u32; 256] = [0; 256];

    for i in 0..4 {
      for j in 0..4 {
        for k in 0..4 {
          for l in 0..4 {
            let value: f64 = 0.5 + f64::from(MAGIC[i][j]) * factor + (f64::from(MAGIC[k][l]) / 16.0) * factor;

            dither[(4 * k + i) * 16 + 4 * l + j] = value.trunc() as u32;
          }
        }
      }
    }

    dither
  }
}
