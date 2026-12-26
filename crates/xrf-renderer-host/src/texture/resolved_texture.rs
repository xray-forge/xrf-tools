/// Texture reference already resolved by its render source, as a level does when it opens.
pub struct ResolvedTexture {
  /// Reference as the source's surfaces write it.
  pub reference: String,
  /// Resolved file, or `None` when the reference resolves to nothing.
  pub logical_path: Option<String>,
}
