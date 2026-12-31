/// Colours of tool drawings as linear RGB from 0 to 1, distinct so captures tell them apart.
pub(crate) struct GameDrawColors;

impl GameDrawColors {
  /// Outline and box of the inspected object, and the mark of an undrawn one: amber `#f5aa4d`, the level viewer's
  /// accent.
  pub(crate) const SELECTION: [f32; 3] = [0.961, 0.667, 0.302];

  /// Actor marker while the view follows something else: cyan `#00e5ff`.
  pub(crate) const ACTOR: [f32; 3] = [0.0, 0.898, 1.0];

  /// Squad with an online member: magenta `#e040fb`.
  pub(crate) const SQUAD_ONLINE: [f32; 3] = [0.878, 0.251, 0.984];

  /// Squad with no online member: dim purple `#7b3f86`.
  pub(crate) const SQUAD_OFFLINE: [f32; 3] = [0.482, 0.247, 0.525];

  /// Smart terrain post and squad line end: blue `#2979ff`.
  pub(crate) const SMART: [f32; 3] = [0.161, 0.475, 1.0];

  /// Online distance ring and online objects: green `#00e676`.
  pub(crate) const ONLINE: [f32; 3] = [0.0, 0.902, 0.463];

  /// Offline distance ring: red `#ff1744`.
  pub(crate) const OFFLINE_RING: [f32; 3] = [1.0, 0.090, 0.267];

  /// Offline objects: grey `#9e9e9e`.
  pub(crate) const OFFLINE: [f32; 3] = [0.620, 0.620, 0.620];

  /// Game graph vertices and edges: pale grey `#e0e0e0`.
  pub(crate) const GRAPH: [f32; 3] = [0.878, 0.878, 0.878];

  /// Ladder boxes: yellow `#ffd600`.
  pub(crate) const LADDER: [f32; 3] = [1.0, 0.839, 0.0];

  /// Climbing side and points of a ladder: white `#ffffff`.
  pub(crate) const LADDER_FRONT: [f32; 3] = [1.0, 1.0, 1.0];

  /// Volume that holds nobody: light blue `#80d8ff`.
  pub(crate) const VOLUME: [f32; 3] = [0.502, 0.847, 1.0];

  /// Volume that holds somebody: lime `#c6ff00`.
  pub(crate) const VOLUME_OCCUPIED: [f32; 3] = [0.776, 1.0, 0.0];

  /// Path of a creature walking or arrived: teal `#1de9b6`.
  pub(crate) const PATH: [f32; 3] = [0.114, 0.914, 0.714];

  /// Path of a creature giving way to another: orange `#ff9100`.
  pub(crate) const PATH_GIVING_WAY: [f32; 3] = [1.0, 0.569, 0.0];

  /// Path of a creature blocked or without a way: light red `#ff5252`.
  pub(crate) const PATH_BLOCKED: [f32; 3] = [1.0, 0.322, 0.322];

  /// Falling body: red `#ff3d00`.
  pub(crate) const FALL: [f32; 3] = [1.0, 0.239, 0.0];

  /// Living body on the ground: orange `#ffab40`.
  pub(crate) const FALL_LYING: [f32; 3] = [1.0, 0.671, 0.251];

  /// Body getting up: near white `#f5f5f5`.
  pub(crate) const FALL_RISING: [f32; 3] = [0.961, 0.961, 0.961];

  /// Dead body on the ground: dark grey `#757575`.
  pub(crate) const FALL_DEAD: [f32; 3] = [0.459, 0.459, 0.459];

  /// Projectile whose engine burns: red `#ff1744`.
  pub(crate) const PROJECTILE_BURNING: [f32; 3] = [1.0, 0.090, 0.267];

  /// Projectile in flight: yellow `#ffea00`.
  pub(crate) const PROJECTILE_FLYING: [f32; 3] = [1.0, 0.918, 0.0];

  /// Projectile lying still: grey `#9e9e9e`.
  pub(crate) const PROJECTILE_RESTING: [f32; 3] = [0.620, 0.620, 0.620];

  /// Creature staggering: violet `#7c4dff`.
  pub(crate) const STAGGER: [f32; 3] = [0.486, 0.302, 1.0];

  /// Creature worn down by hits: dim violet `#4a3a78`.
  pub(crate) const STAGGER_WORN: [f32; 3] = [0.290, 0.227, 0.471];

  /// Navigation polygons by the floors under them, the fifth floor as the first: green `#66ff33`, blue `#40a9ff`,
  /// yellow `#ffee33` and violet `#c08cff`.
  pub(crate) const NAVIGATION_FLOORS: [[f32; 3]; 4] = [
    [0.400, 1.0, 0.200],
    [0.251, 0.663, 1.0],
    [1.0, 0.933, 0.200],
    [0.753, 0.549, 1.0],
  ];

  /// Navigation link a creature drops down: orange `#ff9100`.
  pub(crate) const NAVIGATION_DROP: [f32; 3] = [1.0, 0.569, 0.0];

  /// Ground nobody gets to on foot, and the navigation link nobody walks across: red `#ff1744`.
  pub(crate) const NAVIGATION_CLOSED: [f32; 3] = [1.0, 0.090, 0.267];
}
