use xrf_renderer_core::UploadContext;

use crate::context::gpu_context::GpuContext;
use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::staged_texture::StagedTexture;
use crate::tests::support::test_context::{create_own_test_context, create_test_context};

fn read_level(context: &GpuContext, texture: &wgpu::Texture, level: u32, size: (u32, u32)) -> Vec<u8> {
  let row: u32 = (size.0 * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
  let readback: wgpu::Buffer = context.device.create_buffer(&wgpu::BufferDescriptor {
    label: None,
    size: u64::from(row * size.1 * 2),
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  encoder.copy_texture_to_buffer(
    wgpu::TexelCopyTextureInfo {
      texture,
      mip_level: level,
      origin: wgpu::Origin3d::ZERO,
      aspect: wgpu::TextureAspect::All,
    },
    wgpu::TexelCopyBufferInfo {
      buffer: &readback,
      layout: wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(row),
        rows_per_image: Some(size.1),
      },
    },
    wgpu::Extent3d {
      width: size.0,
      height: size.1,
      depth_or_array_layers: 2,
    },
  );
  context.queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  context.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let mapped: Vec<u8> = readback.slice(..).get_mapped_range().unwrap().to_vec();

  mapped
    .chunks(row as usize)
    .flat_map(|padded| padded[..(size.0 * 4) as usize].iter().copied())
    .collect()
}

// Rows far shorter than the copy alignment are padded in the staging buffer and arrive tight in every level and layer.
#[test]
fn stages_every_level_and_layer_of_a_texture_whose_rows_are_shorter_than_the_alignment() {
  let Some(context) = create_test_context("to stage textures on") else {
    return;
  };
  let sizes: [(u32, u32); 3] = [(4, 2), (2, 1), (1, 1)];
  let texture: DecodedTexture = DecodedTexture {
    format: wgpu::TextureFormat::Rgba8Unorm,
    width: 4,
    height: 2,
    layers: 2,
    is_volume: false,
    levels: sizes
      .iter()
      .enumerate()
      .map(|(level, (width, height))| {
        (0..width * height * 2 * 4)
          .map(|byte| (level as u32 * 64 + byte) as u8)
          .collect()
      })
      .collect(),
    layout: String::from("test"),
    is_expanded: false,
  };
  let staged: StagedTexture = texture
    .stage_layers(
      &UploadContext::new(&context.device),
      "staged",
      2,
      wgpu::TextureUsages::COPY_SRC,
    )
    .expect("the texture stages");
  let gpu: wgpu::Texture = staged.get_texture().clone();
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  staged.record(&mut encoder);
  context.queue.submit([encoder.finish()]);

  for (level, size) in sizes.into_iter().enumerate() {
    assert_eq!(
      read_level(&context, &gpu, level as u32, size),
      texture.levels[level],
      "level {level}"
    );
  }
}

// Two layers of nine megabytes: the second starts in the first staging page and ends in the next.
#[test]
fn stages_a_texture_larger_than_a_staging_page() {
  let Some(context) = create_test_context("to stage textures on") else {
    return;
  };
  let (width, height): (u32, u32) = (2048, 1152);
  let texture: DecodedTexture = DecodedTexture {
    format: wgpu::TextureFormat::Rgba8Unorm,
    width,
    height,
    layers: 2,
    is_volume: false,
    levels: vec![bytemuck::cast_slice(&(0..width * height * 2).collect::<Vec<u32>>()).to_vec()],
    layout: String::from("test"),
    is_expanded: false,
  };
  let staged: StagedTexture = texture
    .stage_layers(
      &UploadContext::new(&context.device),
      "staged",
      2,
      wgpu::TextureUsages::COPY_SRC,
    )
    .expect("the texture stages");
  let gpu: wgpu::Texture = staged.get_texture().clone();
  let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

  staged.record(&mut encoder);
  context.queue.submit([encoder.finish()]);

  assert!(read_level(&context, &gpu, 0, (width, height)) == texture.levels[0]);
}

/// A refused texture stands in for one without memory; either would invalidate every texture bound beside it.
#[test]
fn refuses_a_texture_the_gpu_cannot_make() {
  let Some(context) = create_own_test_context("to lose") else {
    return;
  };
  let create = |width: u32| DecodedTexture {
    format: wgpu::TextureFormat::Bc1RgbaUnorm,
    width,
    height: 4,
    layers: 1,
    is_volume: false,
    levels: vec![vec![0; 8]],
    layout: String::from("test"),
    is_expanded: false,
  };
  let is_staged = |width: u32| -> bool {
    create(width)
      .stage_layers(
        &UploadContext::new(&context.device),
        "staged",
        1,
        wgpu::TextureUsages::empty(),
      )
      .is_ok()
  };

  assert!(is_staged(4));
  assert!(!is_staged(3), "a block cut short");
  assert!(create(4).upload(&context.device, &context.queue, "uploaded").is_ok());
  assert!(create(3).upload(&context.device, &context.queue, "uploaded").is_err());

  context.device.destroy();

  assert!(!is_staged(4));
}
