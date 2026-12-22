use std::sync::mpsc::Sender;
use std::sync::{Arc, Weak};

use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderAssetSource, RenderSky, WeatherTextureKind, get_texture_name};
use xrf_streaming::{LoadPriority, LoadWorkers, LoaderReceiver};

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;
use crate::scene::texture::weather_textures::WeatherTextures;

/// Frames a texture no viewport asks for is kept, so the skies of a weather faded away a moment ago come back at once.
const KEPT_FRAMES: u64 = 600;

/// A half in every channel, which ripples nothing, for a volume until its file is up.
const PLACEHOLDER_VOLUME: [u8; 4] = [128, 128, 128, 128];

/// The mean of `default_clear`'s noon irradiance, which a sky cube shows until its file is up.
const PLACEHOLDER_SKY: [u8; 4] = [128, 130, 140, 255];

/// What a texture load came to, sent from a loader thread: the texture, by its source's scope and its reference, and
/// the number the load was asked under.
struct SkyTextureLoad {
  scope: String,
  reference: String,
  number: u64,
  texture: Result<Option<DecodedTexture>, String>,
}

/// One weather texture: its view once up, whether its load settled, and the sources it is read for.
struct SkyTextureEntry {
  kind: WeatherTextureKind,
  /// The sources that asked for it, in the order they first did, held weakly since a texture outlives a closed level.
  sources: Vec<Weak<dyn RenderAssetSource>>,
  view: Option<(wgpu::TextureView, WeatherTextureUpload)>,
  /// The number its last load was asked under: an earlier one still on its way is dropped when it lands.
  asked: u64,
  /// Whether it is up, or given up on for good.
  is_settled: bool,
  /// The frame it was last asked for.
  used: u64,
}

impl SkyTextureEntry {
  /// Notes that `source` asks for it; answers whether it never did before.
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

/// The weather's textures, skies and their irradiance cubes, clouds, rain and what it wets with, by the scope their
/// source resolves them in and their reference, so two installations' files of one reference stay apart: loaded the
/// first time a viewport asks for one, and let go once none has asked for a while.
pub(crate) struct WeatherTextureCache {
  entries: HashMap<String, HashMap<String, SkyTextureEntry>>,
  sender: Sender<SkyTextureLoad>,
  receiver: LoaderReceiver<SkyTextureLoad>,
  placeholder_cube: wgpu::TextureView,
  placeholder_flat: wgpu::TextureView,
  placeholder_volume: wgpu::TextureView,
  frame: u64,
  /// Loads so far, which numbers each load.
  loads: u64,
  /// Uploads so far, which numbers each upload.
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

  /// Asks for a texture, loading it on a loader thread the first time; answers whether it is up or given up on.
  pub(crate) fn request(
    &mut self,
    reference: &str,
    kind: WeatherTextureKind,
    source: &Arc<dyn RenderAssetSource>,
  ) -> bool {
    let (scope, frame): (&str, u64) = (source.get_texture_scope(reference), self.frame);

    if let Some(entry) = self.get_entry_mut(scope, reference) {
      entry.used = frame;

      // Asked for by a source opened since, as a level reopened: the file may have changed meanwhile, so it is read
      // again, once for each source however many ask in turn, the texture shown until it lands.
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

  /// The textures as one source reads them, each by the scope it resolves that one in.
  pub(crate) fn scoped<'a>(&'a self, source: &'a dyn RenderAssetSource) -> WeatherTextures<'a> {
    WeatherTextures::new(self, source)
  }

  /// Loads again every texture of these file names (lowercase, without directory or extension), its sources first
  /// forgetting where it resolved: its file changed. Each keeps what it shows until it lands again; one whose sources
  /// are all closed is read again by the next to ask for it.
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

    // Once every source has forgotten, which refuses what an earlier read finds.
    for (reference, source) in reloaded {
      self.load(&reference, &source);
    }
  }

  /// Reads and decodes an entry's texture on a loader thread, in place of any load of it still on its way.
  fn load(&mut self, reference: &str, source: &Arc<dyn RenderAssetSource>) {
    let (sender, source, reference) = (self.sender.clone(), Arc::clone(source), reference.to_owned());
    let scope: String = source.get_texture_scope(&reference).to_owned();

    self.loads += 1;

    let number: u64 = self.loads;

    if let Some(entry) = self.get_entry_mut(&scope, &reference) {
      entry.asked = number;
    }

    self.workers.submit(LoadPriority::Normal, move || {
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

  /// Asks for every texture a sky draws with; answers whether each is up or given up on, the clouds only where shown.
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

  /// Whether a texture of a scope is up or given up on for good; none counts as settled.
  pub(crate) fn is_settled(&self, scope: &str, reference: Option<&str>) -> bool {
    reference.is_none_or(|reference| self.get_entry(scope, reference).is_some_and(|entry| entry.is_settled))
  }

  /// Whether a texture of a scope is up, rather than standing in for itself.
  pub(crate) fn is_up(&self, scope: &str, reference: &str) -> bool {
    self
      .get_entry(scope, reference)
      .is_some_and(|entry| entry.view.is_some())
  }

  /// What samples a texture of a scope: its own once up, its kind's placeholder before, or for none.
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

  /// The upload of a scope's texture; none until uploaded.
  pub(crate) fn get_upload(&self, scope: &str, reference: &str) -> Option<WeatherTextureUpload> {
    self
      .get_entry(scope, reference)
      .and_then(|entry| entry.view.as_ref())
      .map(|(_, upload)| *upload)
  }

  /// Takes what the loaders finished and uploads it, and lets go of what nobody asked for in a while.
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

  /// Whether a texture read is the kind it is drawn as.
  fn is_kind(texture: &DecodedTexture, kind: WeatherTextureKind) -> bool {
    match kind {
      WeatherTextureKind::Cube => !texture.is_volume && texture.layers == DecodedTexture::CUBE_FACES,
      WeatherTextureKind::Flat => texture.is_flat(),
      WeatherTextureKind::Volume => texture.is_volume,
    }
  }

  /// One texel of a colour on every layer, viewed as asked.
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
