use std::collections::BTreeMap;
use std::ops::Range;

use crate::gpu::shipped_shader::ShippedShader;

/// One value of a WGSL struct, its fields written by the names and at the places the shader gives them.
#[derive(Clone)]
pub(crate) struct ShaderRecord {
  fields: BTreeMap<String, Range<usize>>,
  bytes: Vec<u8>,
  /// What its place among others is a multiple of.
  align: usize,
}

impl ShaderRecord {
  /// A record of zeroes for the struct whose fields `body` lists, one a line, `code` declaring the structs among them.
  pub(crate) fn parse(code: &str, body: &str) -> Self {
    let mut fields: BTreeMap<String, Range<usize>> = BTreeMap::new();
    let mut end: usize = 0;
    let mut align: usize = 1;

    for line in body.lines().map(str::trim).filter(|line| !line.is_empty()) {
      let (name, ty) = line.trim_end_matches(',').split_once(": ").expect("a field has a type");
      let place: TypePlace = TypePlace::of(code, ty);
      let start: usize = end.next_multiple_of(place.align);

      end = start + place.size;
      align = align.max(place.align);
      fields.insert(name.to_owned(), start..end);
    }

    Self {
      fields,
      bytes: vec![0; end.next_multiple_of(align)],
      align,
    }
  }

  /// The same with `values` from the start of the field `name`.
  pub(crate) fn with<T: bytemuck::Pod>(mut self, name: &str, values: &[T]) -> Self {
    let values: &[u8] = bytemuck::cast_slice(values);
    let place: Range<usize> = self
      .fields
      .get(name)
      .unwrap_or_else(|| panic!("the struct has no field '{name}'"))
      .clone();

    assert!(values.len() <= place.len(), "'{name}' holds {} bytes", place.len());
    self.bytes[place.start..place.start + values.len()].copy_from_slice(values);

    self
  }

  pub(crate) fn get_bytes(&self) -> &[u8] {
    &self.bytes
  }
}

/// The room a WGSL type takes.
struct TypePlace {
  size: usize,
  align: usize,
}

impl TypePlace {
  fn of(code: &str, ty: &str) -> Self {
    if let Some(inner) = ty.strip_prefix("array<").and_then(|rest| rest.strip_suffix('>')) {
      let (element, count) = inner.rsplit_once(", ").expect("an array in a record is sized");
      let element: Self = Self::of(code, element);

      return Self {
        size: element.size.next_multiple_of(element.align) * count.parse::<usize>().expect("an array's length"),
        align: element.align,
      };
    }

    let (size, align): (usize, usize) = match ty.split_once('<').map_or(ty, |(name, _)| name) {
      "f32" | "i32" | "u32" => (4, 4),
      "vec2" => (8, 8),
      "vec3" => (12, 16),
      "vec4" => (16, 16),
      "mat4x4" => (64, 16),
      name => {
        let record: ShaderRecord = ShippedShader::declare_record(code, name);

        (record.bytes.len(), record.align)
      }
    };

    Self { size, align }
  }
}
