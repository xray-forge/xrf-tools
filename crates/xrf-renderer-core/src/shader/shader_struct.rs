use crate::shader::shader_member::ShaderMember;
use crate::shader::shader_type::ShaderType;

/// Struct shared by a shader and Rust, declared in Rust with `#[derive(ShaderStruct)]`.
///
/// The derive computes WGSL's layout, asserts at compile time that Rust's matches, and writes the WGSL declaration.
pub trait ShaderStruct: ShaderType {
  /// Members in order, without padding.
  const MEMBERS: &'static [ShaderMember];

  /// Returns the struct's WGSL declaration.
  fn get_wgsl_declaration() -> String {
    let members: String = Self::MEMBERS
      .iter()
      .map(|member| format!("  {}: {},\n", member.name, (member.get_wgsl_name)()))
      .collect();

    format!("struct {} {{\n{members}}}\n", Self::get_wgsl_name())
  }
}
