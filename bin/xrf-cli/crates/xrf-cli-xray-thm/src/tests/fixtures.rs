//! Thumbnails of each kind the `xray-thm` commands read, written through `xray-thm` in the SDK's order.

use xray_thm::{ThmBumpChunk, ThmBumpMode, ThmFile, ThmGroupFile, ThmObjectFile, ThmSoundFile, ThmThumbnailChunk};
use xrf_error::XrfResult;
use xrf_image::{Rgba, RgbaImage};

/// Creates a compressed preview, as the SDK draws one for an object or a group.
pub(crate) fn preview() -> XrfResult<ThmThumbnailChunk> {
  ThmThumbnailChunk::encode(&RgbaImage::from_fn(
    ThmThumbnailChunk::SIZE,
    ThmThumbnailChunk::SIZE,
    |x, y| Rgba([x as u8, y as u8, 90, 255]),
  ))
}

/// Creates a texture descriptor that declares a used bump, as most shipped descriptors do.
pub(crate) fn texture_descriptor() -> ThmFile {
  ThmFile {
    bump: Some(ThmBumpChunk {
      mode: ThmBumpMode::Use,
      name: String::from("ston\\ston_beton05_bump"),
      ..ThmBumpChunk::default()
    }),
    ..ThmFile::new_texture()
  }
}

/// Creates an object's thumbnail with its preview and size.
pub(crate) fn object_thumbnail() -> XrfResult<ThmObjectFile> {
  Ok(ThmObjectFile {
    thumbnail: preview()?,
    face_count: 1200,
    vertex_count: 640,
    extra: Vec::new(),
    trailing: Vec::new(),
  })
}

/// Creates a group's thumbnail with its preview and objects, stamped with the object type as the SDK does.
pub(crate) fn group_thumbnail() -> XrfResult<ThmGroupFile> {
  Ok(ThmGroupFile {
    thumbnail: preview()?,
    objects: vec![String::from("trees\\tree_pine_01"), String::from("rocks\\rock_02")],
    extra: Vec::new(),
    trailing: Vec::new(),
  })
}

/// Creates a sound's thumbnail, quieter and nearer than the constructor's defaults.
pub(crate) fn sound_thumbnail() -> ThmSoundFile {
  ThmSoundFile {
    quality: 0.4,
    min_distance: 2.0,
    max_distance: 80.0,
    ..ThmSoundFile::new_sound()
  }
}

/// Builds one chunk as the format lays it out: id, payload length, then the payload.
pub(crate) fn raw_chunk(id: u32, payload: &[u8]) -> Vec<u8> {
  [&id.to_le_bytes()[..], &(payload.len() as u32).to_le_bytes(), payload].concat()
}
