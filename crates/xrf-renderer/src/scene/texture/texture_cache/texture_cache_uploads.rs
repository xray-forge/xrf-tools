use std::collections::VecDeque;

use crate::contract::report::texture::render_texture_state::RenderTextureState;
use crate::frame::time_slicing::time_slice_job::TimeSliceJob;
use crate::frame::time_slicing::time_slice_scheduler::TimeSliceScheduler;
use crate::frame::time_slicing::time_slice_ticket::TimeSliceTicket;
use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::loaded_texture::LoadedTexture;
use crate::scene::texture::sequence::played_sequence::PlayedSequence;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_cache::texture_load::TextureLoad;
use crate::scene::texture::texture_cache::texture_slot::TextureSlot;
use crate::scene::texture::texture_cache::texture_upload::TextureUpload;
use crate::scene::texture::texture_role::TextureRole;
use crate::scene::texture::texture_upload_pace::TextureUploadPace;

/// Bytes of texture uploaded at most each frame while a level opens, so an open spreads its uploads rather than
/// stalling a frame.
const UPLOAD_BYTES: u64 = 64 * 1024 * 1024;

/// Textures offered at most a frame once every level stands; milliseconds a byte of one costs to upload, and frames
/// one waits at most.
const UPLOADS_OFFERED: usize = 16;
const UPLOAD_SEED: f32 = 3e-8;
const UPLOAD_WAIT_MOST: u32 = 4;

/// What uploading a texture is named as a job: nothing the timer measures, so its cost stays its seed.
static UPLOAD_PASSES: [&str; 1] = ["texture upload"];

impl TextureCache {
  /// Takes what the loaders finished and uploads it at `pace`, then rebinds the array if a slot changed.
  pub(crate) fn update(
    &mut self,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    scheduler: &mut TimeSliceScheduler,
    pace: TextureUploadPace,
  ) {
    self.take_loads();

    match pace {
      TextureUploadPace::Opening => self.upload_budgeted(device, queue),
      TextureUploadPace::Scheduled => self.upload_granted(device, queue, scheduler),
    }

    if self.is_dirty {
      self.is_dirty = false;
      self.bind_group = Self::create_bind_group(device, &self.layout, &self.sampler, &self.slots);
    }
  }

  /// Takes what the loaders finished, dropping whatever its slot was asked for again since.
  fn take_loads(&mut self) {
    while let Ok(TextureLoad {
      slot,
      generation,
      texture,
      stamp,
    }) = self.receiver.try_recv()
    {
      let Some(held) = self
        .slots
        .get_mut(slot as usize)
        .filter(|held| held.generation == generation)
      else {
        continue;
      };

      held.stamp = stamp;

      match texture {
        Ok(Some(texture)) => self.uploads.push_back(TextureUpload {
          slot,
          generation,
          texture,
        }),
        Ok(None) => self.stand_in(slot, RenderTextureState::Missing),
        Err(reason) => self.stand_in(slot, RenderTextureState::Failed { reason }),
      }
    }

    self
      .uploads
      .retain(|upload| self.slots[upload.slot as usize].generation == upload.generation);
  }

  /// Uploads up to `UPLOAD_BYTES`, and the first whatever its size, so one larger is not held forever.
  fn upload_budgeted(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
    let mut spent: u64 = 0;

    while spent < UPLOAD_BYTES
      && let Some(TextureUpload { slot, texture, .. }) = self.uploads.pop_front()
    {
      spent += texture.get_size();
      self.upload(device, queue, slot, &texture);
    }

    self.waited = 0;
  }

  /// Uploads those of the first `UPLOADS_OFFERED` that `scheduler` grants, in a round of their own; the others keep
  /// their places.
  fn upload_granted(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, scheduler: &mut TimeSliceScheduler) {
    if self.uploads.is_empty() {
      return;
    }

    let later: VecDeque<TextureUpload> = self.uploads.split_off(self.uploads.len().min(UPLOADS_OFFERED));
    let offered: VecDeque<TextureUpload> = std::mem::take(&mut self.uploads);
    let tickets: Vec<TimeSliceTicket> = offered
      .iter()
      .map(|upload| {
        scheduler.offer(TimeSliceJob::new_waiting(
          &UPLOAD_PASSES,
          UPLOAD_SEED,
          upload.texture.get_size() as f32,
          self.waited,
          UPLOAD_WAIT_MOST,
        ))
      })
      .collect();

    scheduler.grant();

    for (upload, ticket) in offered.into_iter().zip(tickets) {
      if scheduler.is_granted(ticket) {
        self.upload(device, queue, upload.slot, &upload.texture);
      } else {
        self.uploads.push_back(upload);
      }
    }

    self.waited = if self.uploads.is_empty() { 0 } else { self.waited + 1 };
    self.uploads.extend(later);
  }

  /// Uploads a loaded texture into its slot: a sequence's frames played into it from then on.
  fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, slot: u32, loaded: &LoadedTexture) {
    // Whatever it held before, a sequence or not, is replaced.
    self.sequences.remove(&slot);

    let texture: &DecodedTexture = loaded.get_decoded();
    // One view the device refuses would make the whole bindless group invalid, and every surface with it.
    let limits: wgpu::Limits = device.limits();

    if !texture.is_within(&limits) {
      let reason: String = format!(
        "{} by {} texels in {} layers, past the {} a side and {} layers the device holds",
        texture.width, texture.height, texture.layers, limits.max_texture_dimension_2d, limits.max_texture_array_layers
      );

      self.stand_in(slot, RenderTextureState::Failed { reason });

      return;
    }

    let view: wgpu::TextureView = match loaded {
      // The bindless array holds two dimensional textures alone, so a cube or a volume named as a level texture is
      // refused rather than drawn by its first face. A sequence stacks flat frames alone.
      LoadedTexture::Still(texture) if !texture.is_flat() => {
        let kind: &str = if texture.is_volume { "a volume" } else { "a cube map" };

        self.stand_in(
          slot,
          RenderTextureState::Failed {
            reason: format!("It is {kind}, and a level texture is drawn flat"),
          },
        );

        return;
      }
      LoadedTexture::Still(texture) => texture.upload(device, queue, "level texture"),
      LoadedTexture::Sequence(sequence) => {
        let (played, view): (PlayedSequence, wgpu::TextureView) = PlayedSequence::upload(device, queue, sequence);

        self.sequences.insert(slot, played);

        view
      }
    };
    let held: &mut TextureSlot = &mut self.slots[slot as usize];

    held.view = view;
    held.is_blue_free = held.role == TextureRole::Distortion && !texture.has_blue();
    held.state = RenderTextureState::Loaded {
      width: texture.width,
      height: texture.height,
      levels: texture.levels.len() as u32,
      layout: texture.layout.clone(),
      is_expanded: texture.is_expanded,
    };
    self.is_dirty = true;
  }

  /// Stands something in for a texture that cannot be had, in place of any it showed before: a checker for a base, so
  /// the gap is seen, else its role's neutral.
  fn stand_in(&mut self, slot: u32, state: RenderTextureState) {
    self.sequences.remove(&slot);

    let held: &mut TextureSlot = &mut self.slots[slot as usize];

    held.view = if held.role == TextureRole::Base {
      self.checker.clone()
    } else {
      self.neutral[held.role as usize].clone()
    };
    held.is_blue_free = false;
    held.state = state;
    self.is_dirty = true;
  }
}
