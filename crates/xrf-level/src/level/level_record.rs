use xrf_chunk::{ChunkWriter, XrayWrite};
use xrf_error::XrfResult;

use crate::level::dynamic_lights::level_dynamic_light::LevelDynamicLight;
use crate::level::dynamic_lights::level_dynamic_lights_chunk::LevelDynamicLightsChunk;
use crate::level::glows::level_glow::LevelGlow;
use crate::level::glows::level_glows_chunk::LevelGlowsChunk;
use crate::level::level_header_chunk::LevelHeaderChunk;
use crate::level::portals::level_portal::LevelPortal;
use crate::level::portals::level_portals_chunk::LevelPortalsChunk;
use crate::level::sectors::level_sector::LevelSector;
use crate::level::sectors::level_sectors_chunk::LevelSectorsChunk;
use crate::level::shaders::level_shaders_chunk::LevelShadersChunk;
use crate::level::visuals::level_visual_record::LevelVisualRecord;
use crate::level::visuals::level_visuals_chunk::LevelVisualsChunk;

/// What xrLC writes as a compiled level's `level` file (`CBuild::Run` and `RunAfterLight`, `xrLC/Build.cpp`): the
/// header, the portals, the dynamic lights, the glows, the visuals, the shader table and the sectors, in that order.
/// One left out writes no chunk. [`LevelFile`](crate::LevelFile) reads the file back.
#[derive(Debug)]
pub struct LevelRecord {
  pub header: LevelHeaderChunk,
  pub portals: Option<Vec<LevelPortal>>,
  pub lights: Option<Vec<LevelDynamicLight>>,
  pub glows: Option<Vec<LevelGlow>>,
  pub visuals: Option<Vec<LevelVisualRecord>>,
  pub shaders: Option<LevelShadersChunk>,
  pub sectors: Option<Vec<LevelSector>>,
}

impl LevelRecord {
  /// Writes the file in xrLC's chunk order, each visual and each sector a chunk numbered by its index.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    Self::put(writer, LevelHeaderChunk::CHUNK_ID, |chunk| chunk.write_xr(&self.header))?;

    if let Some(portals) = &self.portals {
      Self::put(writer, LevelPortalsChunk::CHUNK_ID, |chunk| {
        portals.iter().try_for_each(|portal| chunk.write_xr(portal))
      })?;
    }

    if let Some(lights) = &self.lights {
      Self::put(writer, LevelDynamicLightsChunk::CHUNK_ID, |chunk| {
        lights.iter().try_for_each(|light| chunk.write_xr(light))
      })?;
    }

    if let Some(glows) = &self.glows {
      Self::put(writer, LevelGlowsChunk::CHUNK_ID, |chunk| {
        glows.iter().try_for_each(|glow| chunk.write_xr(glow))
      })?;
    }

    if let Some(visuals) = &self.visuals {
      Self::put(writer, LevelVisualsChunk::CHUNK_ID, |chunk| {
        visuals
          .iter()
          .enumerate()
          .try_for_each(|(index, visual)| Self::put(chunk, index as u32, |inner| visual.write(inner)))
      })?;
    }

    if let Some(shaders) = &self.shaders {
      Self::put(writer, LevelShadersChunk::CHUNK_ID, |chunk| chunk.write_xr(shaders))?;
    }

    if let Some(sectors) = &self.sectors {
      Self::put(writer, LevelSectorsChunk::CHUNK_ID, |chunk| {
        sectors.iter().enumerate().try_for_each(|(index, sector)| {
          Self::put(chunk, index as u32, |inner| {
            Self::put(inner, LevelSector::ROOT_CHUNK_ID, |root| {
              Ok(root.write_u32(sector.root)?)
            })?;
            Self::put(inner, LevelSector::PORTALS_CHUNK_ID, |portals| {
              sector
                .portals
                .iter()
                .try_for_each(|portal| Ok(portals.write_u16(*portal)?))
            })
          })
        })
      })?;
    }

    Ok(())
  }

  /// Writes what `fill` puts in a chunk as chunk `id` of `writer`.
  fn put(writer: &mut ChunkWriter, id: u32, fill: impl FnOnce(&mut ChunkWriter) -> XrfResult) -> XrfResult {
    let mut chunk: ChunkWriter = ChunkWriter::new();

    fill(&mut chunk)?;
    chunk.flush_chunk_into(&mut writer.buffer, id)?;

    Ok(())
  }
}
