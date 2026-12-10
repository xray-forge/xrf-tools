use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use xrf_error::{XrfError, XrfResult};
use xrf_renderer::EmbeddedShaders;
use xrf_renderer_core::ShaderSource;

use crate::gpu::shader_record::ShaderRecord;
use crate::gpu::shipped_binding::ShippedBinding;

/// The shipped WGSL as a bench compiles and binds it: what it declares is read from its own text, so a buffer or a
/// field renamed, moved or added fails the bench rather than being timed over data the shader takes for something else.
pub(crate) struct ShippedShader;

impl ShippedShader {
  fn append(name: &str, imported: &mut BTreeSet<String>, output: &mut String) -> XrfResult {
    if !imported.insert(name.to_owned()) {
      return Ok(());
    }

    let (_, source) = EmbeddedShaders::list()
      .iter()
      .find(|(module, _)| *module == name)
      .ok_or_else(|| XrfError::invalid(format!("No shipped shader '{name}'")))?;

    for line in source.lines() {
      match line.trim().strip_prefix("#import ") {
        Some(import) => Self::append(import.trim().trim_matches('"'), imported, output)?,
        None => {
          output.push_str(line);
          output.push('\n');
        }
      }
    }

    Ok(())
  }

  /// An empty record of the struct `name`, as `code` declares it.
  pub(crate) fn declare_record(code: &str, name: &str) -> ShaderRecord {
    let (_, rest) = code
      .split_once(&format!("\nstruct {name} {{"))
      .unwrap_or_else(|| panic!("the shader declares no struct '{name}'"));

    ShaderRecord::parse(code, rest.split_once('}').expect("a struct is closed").0)
  }

  /// The layout of each bind group `code` declares and the names bound in it, by their places.
  pub(crate) fn declare_groups(code: &str) -> Vec<BTreeMap<u32, ShippedBinding>> {
    let mut groups: Vec<BTreeMap<u32, ShippedBinding>> = Vec::new();

    for line in code.lines() {
      let Some((group, rest)) = line
        .strip_prefix("@group(")
        .and_then(|rest| rest.split_once(") @binding("))
      else {
        continue;
      };
      let (binding, declared) = rest.split_once(") var").expect("a binding is a variable");
      let (space, named) = match declared.strip_prefix('<') {
        Some(declared) => declared.split_once("> ").expect("an address space is closed"),
        None => ("", declared.trim_start()),
      };
      let buffer = |ty: wgpu::BufferBindingType| wgpu::BindingType::Buffer {
        ty,
        has_dynamic_offset: false,
        min_binding_size: None,
      };
      let picture =
        |sample_type: wgpu::TextureSampleType, view_dimension: wgpu::TextureViewDimension| wgpu::BindingType::Texture {
          sample_type,
          view_dimension,
          multisampled: false,
        };
      let filtered: wgpu::TextureSampleType = wgpu::TextureSampleType::Float { filterable: true };
      let (name, ty) = named.split_once(':').expect("a variable has a type");
      let ty: &str = ty.trim().trim_end_matches(';');
      let count: Option<NonZeroU32> = ty.starts_with("binding_array<").then_some(NonZeroU32::MIN);
      let ty: wgpu::BindingType = match space {
        "uniform" => buffer(wgpu::BufferBindingType::Uniform),
        "storage, read" => buffer(wgpu::BufferBindingType::Storage { read_only: true }),
        "storage, read_write" => buffer(wgpu::BufferBindingType::Storage { read_only: false }),
        _ => match ty {
          "texture_2d<f32>" | "binding_array<texture_2d<f32>>" => picture(filtered, wgpu::TextureViewDimension::D2),
          "texture_2d_array<f32>" => picture(filtered, wgpu::TextureViewDimension::D2Array),
          "texture_cube<f32>" => picture(filtered, wgpu::TextureViewDimension::Cube),
          "texture_3d<f32>" => picture(filtered, wgpu::TextureViewDimension::D3),
          "texture_depth_2d" => picture(wgpu::TextureSampleType::Depth, wgpu::TextureViewDimension::D2),
          "texture_depth_2d_array" => picture(wgpu::TextureSampleType::Depth, wgpu::TextureViewDimension::D2Array),
          "texture_storage_3d<rgba16float, write>" => wgpu::BindingType::StorageTexture {
            access: wgpu::StorageTextureAccess::WriteOnly,
            format: wgpu::TextureFormat::Rgba16Float,
            view_dimension: wgpu::TextureViewDimension::D3,
          },
          "sampler" => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
          "sampler_comparison" => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
          _ => panic!("a bench binds no '{line}'"),
        },
      };
      let group: usize = group.parse().expect("a group is numbered");

      if groups.len() <= group {
        groups.resize_with(group + 1, BTreeMap::new);
      }

      groups[group].insert(
        binding.parse().expect("a binding is numbered"),
        ShippedBinding {
          name: name.to_owned(),
          ty,
          count,
        },
      );
    }

    groups
  }
}

impl ShaderSource for ShippedShader {
  fn compose(&self, module: &str) -> XrfResult<String> {
    let mut output: String = String::new();

    Self::append(module, &mut BTreeSet::new(), &mut output)?;

    Ok(output)
  }
}
