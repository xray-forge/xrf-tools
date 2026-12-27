//! Two kinds shaped like a game's, and loads of them from text.

use xrf_collections::BTreeMap;

use crate::issue::definition_issues::DefinitionIssues;
use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::read::definition_reference::DefinitionReference;
use crate::schema::definition_kind::DefinitionKind;
use crate::source::definition_layer::DefinitionLayer;
use crate::source::definition_source::DefinitionSource;
use crate::{Definition, DefinitionChoice};

/// Path of the first layer's file.
pub(crate) const BASE: &str = "base.ltx";

/// Path of the second layer's file.
pub(crate) const MOD: &str = "mod.ltx";

/// Rifle and the two effects it refers to, with no issue.
pub(crate) const RIFLE: &str = "\
[weapon.wpn_ak74]
hud_scale = 0.5
on_hit = bleeding

[weapon.wpn_ak74.fire]
rate = 570 ; rounds a minute
modes = single, automatic

[effect.bleeding]
kind = timed

[effect.bleeding.changes]
1.attribute = health
1.amount = -0.1
2.attribute = power
2.amount = -0.2

[effect.burning]
kind = instant
";

pub(crate) struct WeaponKind;

impl DefinitionKind for WeaponKind {
  const NAME: &'static str = "weapon";
}

pub(crate) struct EffectKind;

impl DefinitionKind for EffectKind {
  const NAME: &'static str = "effect";
}

/// A firearm.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = WeaponKind)]
pub(crate) struct Weapon {
  /// How it fires.
  pub(crate) fire: WeaponFire,
  /// How steady it is; without one it never sways.
  pub(crate) sway: Option<WeaponSway>,
  /// Its size in the hands.
  #[field(default = 1.0, above = 0, max = 2)]
  pub(crate) hud_scale: f32,
  /// The effect of its hits.
  pub(crate) on_hit: Option<DefinitionReference<EffectKind>>,
}

/// How a firearm fires.
#[derive(Clone, Debug, Definition, PartialEq)]
pub(crate) struct WeaponFire {
  /// How fast it fires.
  #[field(above = 0, max = 6000, unit = "rounds a minute")]
  pub(crate) rate: f32,
  /// The modes it switches between, in order.
  pub(crate) modes: Vec<FireMode>,
}

/// How a firearm sways.
#[derive(Clone, Debug, Definition, PartialEq)]
pub(crate) struct WeaponSway {
  /// How far.
  #[field(min = 0, max = 0.1)]
  pub(crate) amplitude: f32,
}

/// Rounds fired by one trigger pull.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq)]
pub(crate) enum FireMode {
  /// One.
  Single,
  /// As many as it is held for.
  Automatic,
}

/// An effect.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = EffectKind)]
pub(crate) struct Effect {
  /// How long it lasts.
  pub(crate) kind: EffectLength,
  /// What it changes, in order.
  pub(crate) changes: Vec<EffectChange>,
}

/// Duration of an effect.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq)]
pub(crate) enum EffectLength {
  /// Not at all.
  Instant,
  /// A while.
  Timed,
}

/// One change of an effect.
#[derive(Clone, Debug, Definition, PartialEq)]
pub(crate) struct EffectChange {
  /// The attribute changed.
  pub(crate) attribute: String,
  /// By how much.
  pub(crate) amount: f32,
}

/// Both kinds as loaded, with the load's issues.
pub(crate) struct Loaded {
  pub(crate) weapons: BTreeMap<String, Weapon>,
  pub(crate) effects: BTreeMap<String, Effect>,
  pub(crate) issues: DefinitionIssues,
}

impl Loaded {
  /// Returns each issue as a line.
  pub(crate) fn lines(&self) -> Vec<String> {
    self.issues.iter().map(ToString::to_string).collect()
  }
}

/// Creates a layer of `files`, each a path and its text.
pub(crate) fn layer(files: &[(&str, &str)]) -> DefinitionLayer {
  DefinitionLayer {
    files: files
      .iter()
      .map(|(path, text)| DefinitionSource {
        path: String::from(*path),
        bytes: text.as_bytes().to_vec(),
      })
      .collect(),
  }
}

/// Loads both kinds from `layers`.
pub(crate) fn load_layers(layers: &[DefinitionLayer]) -> Loaded {
  let mut loader: DefinitionLoader =
    DefinitionLoader::new(DefinitionKinds::default().with::<Weapon>().with::<Effect>(), layers);

  Loaded {
    weapons: loader.read(),
    effects: loader.read(),
    issues: loader.finish(),
  }
}

/// Loads both kinds from one base layer holding `text`.
pub(crate) fn load(text: &str) -> Loaded {
  load_layers(&[layer(&[(BASE, text)])])
}

/// Loads both kinds from [`RIFLE`] and a mod layer holding `text`.
pub(crate) fn load_mod(text: &str) -> Loaded {
  load_layers(&[layer(&[(BASE, RIFLE)]), layer(&[(MOD, text)])])
}
