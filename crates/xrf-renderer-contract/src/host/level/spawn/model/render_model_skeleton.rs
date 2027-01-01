/// Skeleton of a skinned model, by which the world poses it.
///
/// `binds` holds each bone's bind transform in model space as twelve floats, three basis columns and the translation.
/// `pairs` holds the bones the skeleton overlay joins, child then parent.
#[derive(Clone, Debug, Default)]
pub struct RenderModelSkeleton {
  pub binds: Vec<f32>,
  pub pairs: Vec<(u16, u16)>,
}
