use std::time::Instant;

use xrf_renderer_contract::RenderTextureState;

use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_cache::ready_texture::ReadyTexture;
use crate::scene::texture::texture_cache::texture_binding_source::TextureBindingSource;
use crate::scene::texture::texture_cache::texture_load::TextureLoad;
use crate::scene::texture::texture_cache::texture_slot::TextureSlot;
use crate::scene::texture::texture_upload_pace::TextureUploadPace;

impl TextureCache {
  /// Binds the array again if a slot changed since, for the draws of this frame.
  ///
  /// It costs a loading level milliseconds, so a frame that does not sample the array (`is_sampled`) leaves it, unless
  /// the old binding would keep a freed texture in memory. In play (`pace`), changed mips alone wait
  /// `MIP_BIND_INTERVAL` from the last binding.
  pub(crate) fn rebind(&mut self, device: &wgpu::Device, is_sampled: bool, pace: TextureUploadPace) {
    let is_mip_binding_due: bool = self.has_changed_mips
      && (pace == TextureUploadPace::Loading || self.bound_at.elapsed() >= Self::MIP_BIND_INTERVAL);

    if !(self.is_dirty || is_mip_binding_due) || !(is_sampled || self.is_freed) {
      return;
    }

    xrf_profiler::scope!("bind textures");

    self.is_dirty = false;
    self.is_freed = false;
    self.has_changed_mips = false;
    self.bound_at = Instant::now();

    let source: TextureBindingSource<'_> = TextureBindingSource {
      slots: &self.slots,
      sizes: &self.sizes,
    };

    for binding in &mut self.bindings {
      binding.rebind(device, &self.layout, &source);
    }
  }

  /// Takes the finished loads, dropping those whose slot was requested again since, and records their copies on
  /// `encoder`, which must be submitted before any draw that samples them.
  ///
  /// In play (`pace`), once `PLAY_COPY_BYTES` are recorded the rest waits for the next frame.
  pub(crate) fn take_loads(&mut self, encoder: &mut wgpu::CommandEncoder, pace: TextureUploadPace) {
    let copy_bytes: u64 = match pace {
      TextureUploadPace::Loading => u64::MAX,
      TextureUploadPace::Play => Self::PLAY_COPY_BYTES,
    };

    self.arrivals.extend(self.receiver.try_iter());

    let mut copied: u64 = 0;

    while copied < copy_bytes
      && let Some(TextureLoad {
        slot,
        generation,
        texture,
        stamp,
      }) = self.arrivals.pop_front()
    {
      let Some(held) = self
        .slots
        .get_mut(slot as usize)
        .filter(|held| held.get_generation() == generation)
      else {
        continue;
      };

      let is_changing_mips: bool = std::mem::take(&mut held.is_changing_mips);

      match texture {
        Ok(Some(texture)) => {
          copied += texture.bytes;
          self.bind(encoder, slot, texture, is_changing_mips);
        }
        // The mips it has are still good, so a GPU short of memory keeps them until they are chosen again.
        Err(reason) if is_changing_mips => {
          // Once until it loads again, since every measurement of the views tries it.
          if !held.has_failed_mips {
            log::warn!("Texture '{}' keeps its mips: {reason}", held.reference);
          }

          held.keep_mips();

          continue;
        }
        Ok(None) => self.bind_fallback(slot, RenderTextureState::Missing),
        Err(reason) => self.bind_fallback(slot, RenderTextureState::Failed { reason }),
      }

      self.slots[slot as usize].stamp = stamp;
    }
  }

  /// Records a ready texture's copies on `encoder` and shows it in its slot, replacing any texture or sequence there.
  /// Releases its staging bytes to the budget.
  ///
  /// The array is bound again at once, or within `MIP_BIND_INTERVAL` when only its mips changed (`is_changing_mips`).
  fn bind(&mut self, encoder: &mut wgpu::CommandEncoder, slot: u32, texture: ReadyTexture, is_changing_mips: bool) {
    let ReadyTexture {
      view,
      staged,
      sequence,
      state,
      chain,
      is_blue_free,
      bytes,
      reservation,
    } = texture;
    let held: &mut TextureSlot = &mut self.slots[slot as usize];

    for texture in staged {
      texture.record(encoder);
    }

    drop(reservation);

    held.view = view;
    held.is_blue_free = is_blue_free;
    held.state = state;
    held.bytes = bytes;

    if is_changing_mips {
      self.has_changed_mips = true;
    } else {
      self.is_dirty = true;
    }

    self.revision += 1;

    held.chain = chain;
    held.has_failed_mips = false;
    held.adopt_mips();

    // Written even when it has none, since the slot may have held another texture.
    let size: [u32; 2] = chain.map_or([0; 2], |chain| [chain.width, chain.height]);

    self.queue.write_buffer(
      &self.sizes,
      u64::from(slot) * size_of::<[u32; 2]>() as u64,
      bytemuck::cast_slice(&size),
    );

    match sequence {
      Some(played) => self.sequences.insert(slot, played),
      None => self.sequences.remove(&slot),
    };

    // The quality may have changed since a first read took its limit.
    self.update_mips(slot);
  }

  /// Binds a fallback for a texture that could not be loaded: a visible checker for a base texture, else its role's
  /// neutral.
  fn bind_fallback(&mut self, slot: u32, state: RenderTextureState) {
    self.sequences.remove(&slot);

    let held: &mut TextureSlot = &mut self.slots[slot as usize];

    held.view = if held.role.is_diffuse() {
      self.checker.clone()
    } else {
      self.neutral[held.role as usize].clone()
    };
    held.is_blue_free = false;
    held.state = state;
    held.bytes = 0;
    held.chain = None;
    self.is_dirty = true;
  }
}
