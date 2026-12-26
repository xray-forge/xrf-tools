use crate::frame::targets::view_targets::ViewTargets;

/// G-buffers of the reflection probe's faces as last drawn, which let a face be relit without a redraw; and a spare
/// that a redrawn face fills band by band before it takes the face's place.
///
/// Each target is one array with a layer per face and the spare, imported into the frame graph whole. A draw attaches
/// its layer and the resolve reads it by index. An imported one-layer view would be declared as its whole array, and
/// every draw would attach the first layer.
pub(crate) struct ReflectionProbeFaces {
  /// Texels a side each face is drawn at.
  pub drawn: u32,
  /// Arrays in the order of `ReflectionProbeFaces::FORMATS`, viewed whole.
  arrays: [wgpu::TextureView; 4],
  /// Layer of each face. The spare has the one left over.
  slots: [u32; 6],
  spare: u32,
}

impl ReflectionProbeFaces {
  /// Labels and formats of a face's G-buffer.
  pub(crate) const FORMATS: [(&'static str, wgpu::TextureFormat); 4] = [
    ("reflection_probe albedo", ViewTargets::ALBEDO),
    ("reflection_probe normal", ViewTargets::NORMAL),
    ("reflection_probe material", ViewTargets::MATERIAL),
    ("reflection_probe depth", ViewTargets::DEPTH),
  ];
  /// Layers of an array: one per face, and the spare.
  const LAYERS: u32 = 7;

  pub(crate) fn new(device: &wgpu::Device, drawn: u32) -> Self {
    Self {
      drawn,
      arrays: Self::FORMATS.map(|(label, format)| {
        device
          .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
              width: drawn,
              height: drawn,
              depth_or_array_layers: Self::LAYERS,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
          })
          .create_view(&wgpu::TextureViewDescriptor {
            label: Some(label),
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
          })
      }),
      slots: std::array::from_fn(|face| face as u32),
      spare: 6,
    }
  }

  /// Returns the albedo, normal, material and depth arrays, viewed whole.
  pub(crate) fn get_arrays(&self) -> &[wgpu::TextureView; 4] {
    &self.arrays
  }

  /// Returns the layer that holds a face's G-buffer.
  pub(crate) fn get_face_layer(&self, face: u32) -> u32 {
    self.slots[face as usize]
  }

  /// Returns the layer a face is redrawn into band by band.
  pub(crate) fn get_spare_layer(&self) -> u32 {
    self.spare
  }

  /// Swaps the completed spare into a face's place. The face's old layer becomes the spare.
  pub(crate) fn swap(&mut self, face: u32) {
    std::mem::swap(&mut self.slots[face as usize], &mut self.spare);
  }
}
