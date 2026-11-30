/// Every colour the developer's tools draw into the game's view, in one place, as raw red, green and blue from 0 to 1,
/// each picked apart from the others so a capture tells them apart.
pub(crate) struct GameDrawColors;

impl GameDrawColors {
  /// The inspected object's outline and box, and the mark of one nothing draws: amber, `#f5aa4d`, the level viewer's
  /// accent.
  pub(crate) const SELECTION: [f32; 3] = [0.961, 0.667, 0.302];

  /// The actor's marker while the view follows anything else: cyan, `#00e5ff`.
  pub(crate) const ACTOR: [f32; 3] = [0.0, 0.898, 1.0];

  /// A squad with a member online: magenta, `#e040fb`.
  pub(crate) const SQUAD_ONLINE: [f32; 3] = [0.878, 0.251, 0.984];

  /// A squad with none online: dim purple, `#7b3f86`.
  pub(crate) const SQUAD_OFFLINE: [f32; 3] = [0.482, 0.247, 0.525];

  /// A smart terrain's post, and the end of a squad's line at it: blue, `#2979ff`, far from the selection's amber.
  pub(crate) const SMART: [f32; 3] = [0.161, 0.475, 1.0];

  /// The online distance's ring, and an object switched online: green, `#00e676`.
  pub(crate) const ONLINE: [f32; 3] = [0.0, 0.902, 0.463];

  /// The offline distance's ring: red, `#ff1744`.
  pub(crate) const OFFLINE_RING: [f32; 3] = [1.0, 0.090, 0.267];

  /// An object switched offline: grey, `#9e9e9e`.
  pub(crate) const OFFLINE: [f32; 3] = [0.620, 0.620, 0.620];

  /// The game graph's vertices and edges: pale grey, `#e0e0e0`.
  pub(crate) const GRAPH: [f32; 3] = [0.878, 0.878, 0.878];
}
