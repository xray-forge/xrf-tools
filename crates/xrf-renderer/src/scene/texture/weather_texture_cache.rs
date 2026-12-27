use std::sync::mpsc::Sender;
use std::sync::{Arc, Weak};

use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderAssetSource, RenderSky, WeatherTextureKind, get_texture_name};
use xrf_streaming::{LoadPriority, LoadWorkers, LoaderReceiver};

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;
use crate::scene::texture::weather_textures::WeatherTextures;

/// Frames an unused texture is kept, so the skies of a recently faded weather return at once.
const KEPT_FRAMES: u64 = 600;

/// Colour of a volume until its file is uploaded: a half in every channel, which gives no ripples.
const PLACEHOLDER_VOLUME: [u8; 4] = [128, 128, 128, 128];

/// Colour of a sky cube until its file is uploaded: the mean of `default_clear`'s noon irradiance.
const PLACEHOLDER_SKY: [u8; 4] = [128, 130, 140, 255];

/// Result of a texture load, sent from a loader thread, with the texture's scope, reference and load number.
struct SkyTextureLoad {
  scope: String,
  reference: String,
  number: u64,
  texture: Result<Option<DecodedTexture>, String>,
}

/// Weather texture: its view once uploaded, its load state and its sources.
struct SkyTextureEntry {
  kind: WeatherTextureKind,
  /// Sources that asked for it, in order of their first request, held weakly since a texture outlives a closed level.
  sources: Vec<Weak<dyn RenderAssetSource>>,
  view: Option<(wgpu::TextureView, WeatherTextureUpload)>,
  /// Number of its last load; an earlier one is dropped when it finishes.
  asked: u64,
  /// Whether it is uploaded or has failed.
  is_settled: bool,
  /// Frame of the last request.
  used: u64,
}

impl SkyTextureEntry {
  /// Records that `source` asks for it, and returns whether this is its first request.
  fn note_source(&mut self, source: &Arc<dyn RenderAssetSource>) -> bool {
    if self
      .sources
      .iter()
      .any(|known| std::ptr::addr_eq(known.as_ptr(), Arc::as_ptr(source)))
    {
      return false;
    }

    self.sources.retain(|known| known.strong_count() > 0);
    self.sources.push(Arc::downgrade(source));

    true
  }
}

/// Weather textures by scope and reference: skies, irradiance cubes, clouds and rain.
///
/// Each is loaded on its first request and dropped after a while without one. The scope keeps files of the same
/// reference from two installations apart.
pub(crate) struct WeatherTextureCache {
  entries: HashMap<String, HashMap<String, SkyTextureEntry>>,
  sender: Sender<SkyTextureLoad>,
  receiver: LoaderReceiver<SkyTextureLoad>,
  placeholder_cube: wgpu::TextureView,
  placeholder_flat: wgpu::TextureView,
  placeholder_volume: wgpu::TextureView,
  frame: u64,
  /// Loads so far, which number each load.
  loads: u64,
  /// Uploads so far, which number each upload.
  uploads: u64,
  workers: LoadWorkers,
}

impl WeatherTextureCache {
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, workers: &LoadWorkers) -> Self {
    let (sender, receiver) = LoaderReceiver::channel();

    Self {
      entries: HashMap::new(),
      sender,
      receiver,
      placeholder_cube: Self::create_solid(
        device,
        queue,
        PLACEHOLDER_SKY,
        DecodedTexture::CUBE_FACES,
        wgpu::TextureViewDimension::Cube,
      ),
      placeholder_flat: Self::create_solid(device, queue, [0, 0, 0, 0], 1, wgpu::TextureViewDimension::D2),
      placeholder_volume: Self::create_solid(
        device,
        queue,
        PLACEHOLDER_VOLUME,
        1,
        wgpu::TextureViewDimension::D2Array,
      ),
      frame: 0,
      loads: 0,
      uploads: 0,
      workers: workers.clone(),
    }
  }

  /// Requests a texture, loading it the first time, and returns whether it is uploaded or has failed.
  pub(crate) fn request(
    &mut self,
    reference: &str,
    kind: WeatherTextureKind,
    source: &Arc<dyn RenderAssetSource>,
  ) -> bool {
    let (scope, frame): (&str, u64) = (source.get_texture_scope(reference), self.frame);

    if let Some(entry) = self.get_entry_mut(scope, reference) {
      entry.used = frame;

      // Requested by a newer source, such as a reopened level, so its file may have changed. It is read again once a
      // source, showing the old texture until then.
      let is_opened_since: bool = entry.note_source(source);
      let is_settled: bool = entry.is_settled;

      if is_opened_since {
        self.load(reference, source);
      }

      return is_settled;
    }

    self.entries.entry(scope.to_owned()).or_default().insert(
      reference.to_owned(),
      SkyTextureEntry {
        kind,
        sources: vec![Arc::downgrade(source)],
        view: None,
        asked: 0,
        is_settled: false,
        used: frame,
      },
    );
    self.load(reference, source);

    false
  }

  /// Returns the textures as `source` resolves them.
  pub(crate) fn scoped<'a>(&'a self, source: &'a dyn RenderAssetSource) -> WeatherTextures<'a> {
    WeatherTextures::new(self, source)
  }

  /// Loads again every texture with one of these file names (lowercase, without directory or extension), after its
  /// sources forget where they resolved.
  ///
  /// Each shows its old texture until the new one arrives. One whose sources are all closed is read again on its next
  /// request.
  pub(crate) fn reload(&mut self, names: &[String]) {
    let mut reloaded: Vec<(String, Arc<dyn RenderAssetSource>)> = Vec::new();

    for (reference, entry) in self.entries.values().flatten() {
      if !names.contains(&get_texture_name(reference)) {
        continue;
      }

      let sources: Vec<Arc<dyn RenderAssetSource>> = entry.sources.iter().filter_map(Weak::upgrade).collect();

      for source in &sources {
        source.forget_textures(names);
      }

      if let Some(source) = sources.last() {
        reloaded.push((reference.clone(), Arc::clone(source)));
      }
    }

    // Loaded only after every source has forgotten, which also refuses results of earlier reads.
    for (reference, source) in reloaded {
      self.load(&reference, &source);
    }
  }

  /// Loads an entry's texture on a loader thread, replacing any load still running for it.
  fn load(&mut self, reference: &str, source: &Arc<dyn RenderAssetSource>) {
    let (sender, source, reference) = (self.sender.clone(), Arc::clone(source), reference.to_owned());
    let scope: String = source.get_texture_scope(&reference).to_owned();

    self.loads += 1;

    let number: u64 = self.loads;

    if let Some(entry) = self.get_entry_mut(&scope, &reference) {
      entry.asked = number;
    }

    self.workers.submit(LoadPriority::Normal, move || {
      xrf_profiler::scope!("load weather texture");

      let texture: Result<Option<DecodedTexture>, String> = source
        .read_texture(&reference)
        .and_then(|bytes| bytes.map(|bytes| DecodedTexture::from_dds(&bytes)).transpose())
        .map_err(|error| error.to_string());

      if let Err(error) = &texture {
        log::warn!("Weather texture '{reference}' cannot be drawn: {error}");
      }

      let _ = sender.send(SkyTextureLoad {
        scope,
        reference,
        number,
        texture,
      });
    });
  }

  /// Requests every texture of a sky, its clouds only when shown, and returns whether each is uploaded or has failed.
  pub(crate) fn request_sky(&mut self, sky: &RenderSky, is_clouded: bool, source: &Arc<dyn RenderAssetSource>) -> bool {
    let cubes = sky.textures.iter().chain(&sky.environments).flatten();
    let clouds = sky.clouds.textures.iter().flatten().filter(|_| is_clouded);
    let mut is_settled: bool = true;

    for reference in cubes {
      is_settled &= self.request(reference, WeatherTextureKind::Cube, source);
    }

    for reference in clouds {
      is_settled &= self.request(reference, WeatherTextureKind::Flat, source);
    }

    is_settled
  }

  /// Returns whether a scope's texture is uploaded or has failed; true for `None`.
  pub(crate) fn is_settled(&self, scope: &str, reference: Option<&str>) -> bool {
    reference.is_none_or(|reference| self.get_entry(scope, reference).is_some_and(|entry| entry.is_settled))
  }

  /// Returns whether a scope's texture is uploaded, rather than shown by its placeholder.
  pub(crate) fn is_up(&self, scope: &str, reference: &str) -> bool {
    self
      .get_entry(scope, reference)
      .is_some_and(|entry| entry.view.is_some())
  }

  /// Returns the view of a scope's texture, or its kind's placeholder before the upload or for `None`.
  pub(crate) fn get_view(&self, scope: &str, reference: Option<&str>, kind: WeatherTextureKind) -> &wgpu::TextureView {
    reference
      .and_then(|reference| self.get_entry(scope, reference))
      .and_then(|entry| entry.view.as_ref())
      .map(|(view, _)| view)
      .unwrap_or(match kind {
        WeatherTextureKind::Cube => &self.placeholder_cube,
        WeatherTextureKind::Flat => &self.placeholder_flat,
        WeatherTextureKind::Volume => &self.placeholder_volume,
      })
  }

  /// Returns the last upload of a scope's texture, or `None` before the first.
  pub(crate) fn get_upload(&self, scope: &str, reference: &str) -> Option<WeatherTextureUpload> {
    self
      .get_entry(scope, reference)
      .and_then(|entry| entry.view.as_ref())
      .map(|(_, upload)| *upload)
  }

  /// Uploads the textures the loaders finished, and drops those not requested for a while.
  pub(crate) fn update(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
    self.frame += 1;

    while let Ok(SkyTextureLoad {
      scope,
      reference,
      number,
      texture,
    }) = self.receiver.try_recv()
    {
      let Some(entry) = self
        .entries
        .get_mut(&scope)
        .and_then(|entries| entries.get_mut(&reference))
        .filter(|entry| entry.asked == number)
      else {
        continue;
      };

      entry.is_settled = true;

      match texture {
        Ok(Some(texture)) if !texture.is_within(&device.limits()) => {
          log::warn!("Weather texture '{reference}' is larger than the device holds");
        }
        Ok(Some(texture)) if Self::is_kind(&texture, entry.kind) => match texture.upload(device, queue, &reference) {
          Ok(view) => {
            self.uploads += 1;
            entry.view = Some((
              view,
              WeatherTextureUpload {
                size: (texture.width, texture.height),
                number: self.uploads,
              },
            ));
          }
          Err(error) => log::warn!("Weather texture '{reference}' cannot be drawn: {error}"),
        },
        Ok(Some(_)) => log::warn!("Weather texture '{reference}' is not the kind it is drawn as"),
        _ => {}
      }
    }

    let frame: u64 = self.frame;

    for entries in self.entries.values_mut() {
      entries.retain(|_, entry| frame.saturating_sub(entry.used) <= KEPT_FRAMES);
    }

    self.entries.retain(|_, entries| !entries.is_empty());
  }

  fn get_entry(&self, scope: &str, reference: &str) -> Option<&SkyTextureEntry> {
    self.entries.get(scope)?.get(reference)
  }

  fn get_entry_mut(&mut self, scope: &str, reference: &str) -> Option<&mut SkyTextureEntry> {
    self.entries.get_mut(scope)?.get_mut(reference)
  }

  /// Returns whether a decoded texture has the dimension its kind is drawn with.
  fn is_kind(texture: &DecodedTexture, kind: WeatherTextureKind) -> bool {
    match kind {
      WeatherTextureKind::Cube => !texture.is_volume && texture.layers == DecodedTexture::CUBE_FACES,
      WeatherTextureKind::Flat => texture.is_flat(),
      WeatherTextureKind::Volume => texture.is_volume,
    }
  }

  /// Creates a texture of one texel of a colour on every layer, viewed as asked.
  fn create_solid(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    color: [u8; 4],
    layers: u32,
    dimension: wgpu::TextureViewDimension,
  ) -> wgpu::TextureView {
    use wgpu::util::DeviceExt;

    let texels: Vec<u8> = (0..layers).flat_map(|_| color).collect();

    device
      .create_texture_with_data(
        queue,
        &wgpu::TextureDescriptor {
          label: Some("sky placeholder"),
          size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: layers,
          },
          mip_level_count: 1,
          sample_count: 1,
          dimension: wgpu::TextureDimension::D2,
          format: wgpu::TextureFormat::Rgba8Unorm,
          usage: wgpu::TextureUsages::TEXTURE_BINDING,
          view_formats: &[],
          texture_binding_view_dimension: None,
        },
        Default::default(),
        &texels,
      )
      .create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(dimension),
        ..Default::default()
      })
  }
}
