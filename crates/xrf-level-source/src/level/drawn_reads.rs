use std::sync::Arc;

use xrf_chunk::InMemoryChunkDataSource;
use xrf_error::XrfResult;
use xrf_job::parallel;
use xrf_level::LevelGeomSource;
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_vfs::XraySearch;

use crate::level::recorded_read::RecordedRead;
use crate::level::{LevelBundle, LevelSource};
use crate::parts::{LevelGeometryPart, LevelSurfacesPart, LevelTextureReference, LevelTexturesPart};

/// What an open reads of the level it draws: its bundle beside its geometry, then its surfaces and their textures.
pub(crate) struct DrawnReads {
  pub bundle: LevelBundle,
  pub geometry: RecordedRead<Arc<LevelGeomSource<InMemoryChunkDataSource>>>,
  pub surfaces: RecordedRead<Vec<XraySurfaceDescriptor>>,
  pub textures: RecordedRead<Vec<LevelTextureReference>>,
}

impl DrawnReads {
  /// Reads `source` through `search`, which records the bundle alone.
  ///
  /// # Errors
  ///
  /// Returns an error when the bundle or the geometry cannot be read: a level without its geometry draws nothing, so it
  /// does not open, while one that loses it later keeps its part's failure.
  pub(crate) fn read(source: &LevelSource, search: &XraySearch) -> XrfResult<Self> {
    let scope: XrayTextureScope = source.get_texture_scope();
    let (bundle, geometry) = parallel::join(
      || {
        xrf_profiler::scope!("level bundle");

        LevelBundle::read(source, search)
      },
      || {
        xrf_profiler::scope!("level geometry");

        // An open holds no lock, so the largest file of a level decodes on every worker.
        RecordedRead::of(search, |search| LevelGeometryPart::read_parallel(source, search))
      },
    );
    let bundle: LevelBundle = bundle?;
    let geometry: RecordedRead<Arc<LevelGeomSource<InMemoryChunkDataSource>>> = RecordedRead {
      value: Arc::new(geometry.value?),
      inputs: geometry.inputs,
    };

    xrf_profiler::scope!("level surfaces and textures");

    let surfaces: RecordedRead<Vec<XraySurfaceDescriptor>> = RecordedRead::of(search, |search| {
      LevelSurfacesPart::resolve(&bundle.level, search, &scope)
    });
    // Textures resolve over the surfaces, so the surfaces' inputs invalidate them too.
    let textures: RecordedRead<Vec<LevelTextureReference>> = RecordedRead::over(&surfaces, search, |search| {
      LevelTexturesPart::resolve(&bundle.level, &surfaces.value, search, &scope)
    });

    Ok(Self {
      bundle,
      geometry,
      surfaces,
      textures,
    })
  }
}
