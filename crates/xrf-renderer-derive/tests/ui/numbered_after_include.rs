use xrf_renderer_core::{GraphTexture, IncludedParameters, PassParameters};

#[derive(IncludedParameters)]
struct Maps {
  #[texture(d2_array, depth)]
  near: GraphTexture,
}

// A field after an included struct is numbered by hand, though only the compiler counts the struct's bindings.
#[derive(PassParameters)]
#[parameters(group = 0)]
struct Lit {
  #[include]
  maps: Maps,
  #[binding(7)]
  #[texture(d2, float)]
  albedo: GraphTexture,
}

fn main() {}
