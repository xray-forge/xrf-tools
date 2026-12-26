use xrf_lua::XrayLuaMethodCall;

use crate::script::XrayShaderSamplerTexture;

/// Texture a pass binds to a sampler: `shader:sampler("s_nmap"):texture(tex_nmap)`, or on DX10 and later
/// `shader:dx10texture("s_nmap", tex_nmap)`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XrayShaderSampler {
  name: String,
  texture: XrayShaderSamplerTexture,
}

impl XrayShaderSampler {
  /// Method that binds a sampler with its texture, in every renderer's scripts.
  pub const SAMPLER_METHOD: &'static str = "sampler";
  /// Method that binds only a texture, on DX10 and later (`r_dx11Texture` in `dx11ResourceManager_Scripting.cpp`).
  ///
  /// The sampler's state is declared separately by `dx10sampler`.
  pub const TEXTURE_METHOD: &'static str = "dx10texture";

  /// Chained method that sets a `sampler`'s texture.
  const SAMPLER_TEXTURE_METHOD: &'static str = "texture";

  /// Reads a `shader:sampler` or `shader:dx10texture` call, resolving the texture's name in the scope of the call.
  ///
  /// Returns `None` for any other call, or one without a literal sampler name.
  pub fn of(call: &XrayLuaMethodCall) -> Option<Self> {
    let name: String = call.arguments().first()?.as_string()?.to_owned();
    let texture: XrayShaderSamplerTexture = match call.method() {
      Self::SAMPLER_METHOD => XrayShaderSamplerTexture::of(
        call
          .chained_call(Self::SAMPLER_TEXTURE_METHOD)
          .and_then(|texture| texture.argument(0)),
      ),
      Self::TEXTURE_METHOD => XrayShaderSamplerTexture::of(call.arguments().get(1)),
      _ => return None,
    };

    Some(Self { name, texture })
  }

  /// Returns the sampler's name in the shader, such as `s_base`.
  pub fn name(&self) -> &str {
    &self.name
  }

  pub fn texture(&self) -> &XrayShaderSamplerTexture {
    &self.texture
  }
}
