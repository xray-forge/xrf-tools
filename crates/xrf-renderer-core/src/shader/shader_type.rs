use crate::shader::shader_declarations::ShaderDeclarations;

/// Type shared by a shader and Rust: its WGSL name, and its alignment and size by WGSL's host-shareable layout rules.
///
/// Implemented for `f32`, `u32`, `i32`, glam's vectors and matrices with WGSL's layout,
/// [`ShaderAtomicU32`](crate::ShaderAtomicU32), arrays, and every `#[derive(ShaderStruct)]`. A Rust array is a WGSL
/// `array`, never a vector: `[u32; 4]` is `array<u32, 4>`, `UVec4` is `vec4<u32>`. glam's `Mat3` and `Vec3A` have no
/// implementation, because WGSL lays them out differently.
pub trait ShaderType {
  const ALIGN: u64;
  const SIZE: u64;
  /// Whether the type is a struct with its own declaration.
  const IS_STRUCT: bool = false;

  fn get_wgsl_name() -> String;

  /// Adds the struct declarations the type needs: its own and its members'.
  fn declare(_declarations: &mut ShaderDeclarations) {}
}
