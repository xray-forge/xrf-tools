/// Texture reference resolved by its render source, as a level resolves its own at open.
pub struct ResolvedTexture {
  /// Reference as the source's surfaces spell it.
  pub reference: String,
  /// Resolved file, or `None` when the reference resolves to nothing.
  pub logical_path: Option<String>,
}
