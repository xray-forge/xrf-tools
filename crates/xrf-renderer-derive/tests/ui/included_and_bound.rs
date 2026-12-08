use xrf_renderer_core::{GraphTexture, IncludedParameters, PassParameters};

#[derive(IncludedParameters)]
struct Maps {
  #[texture(d2_array, depth)]
  near: GraphTexture,
}

// A field both included and bound, whose second kind would otherwise go unread.
#[derive(PassParameters)]
#[parameters(group = 0)]
struct Lit {
  #[include]
  #[texture(d2, float)]
  maps: Maps,
}

fn main() {}
