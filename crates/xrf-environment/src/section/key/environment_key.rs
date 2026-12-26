use std::fmt::Debug;

use xrf_engine_target::XrayEngine;

use crate::section::key::environment_key_use::EnvironmentKeyUse;
use crate::section::key::environment_value_kind::EnvironmentValueKind;

/// The keys of one kind of environment section: each key's spelling, how the engine parses it, and for each engine
/// whether it reads the key and its default.
pub trait EnvironmentKey: Copy + Ord + Debug + 'static {
  /// Every key, in the order the engine reads them.
  const ALL: &'static [Self];

  /// Returns the key as a config spells it.
  fn get_name(self) -> &'static str;

  /// Returns how the engine parses the value.
  fn get_kind(self) -> EnvironmentValueKind;

  /// Returns whether an engine reads the key, and the value it holds without it.
  fn get_use(self, engine: XrayEngine) -> EnvironmentKeyUse;

  /// Returns the key a config spelling names, or `None` for a key outside the table.
  fn from_name(name: &str) -> Option<Self> {
    Self::ALL.iter().copied().find(|key| key.get_name() == name)
  }
}

/// Declares one section kind's keys: the enum, its serialized spellings, and its [`EnvironmentKey`] table.
macro_rules! declare_environment_keys {
  (
    $(#[$attribute:meta])*
    pub enum $name:ident {
      $(
        $(#[$variant_attribute:meta])*
        $variant:ident = $spelling:literal: $kind:expr, vanilla: $vanilla:expr, extended: $extended:expr;
      )+
    }
  ) => {
    $(#[$attribute])*
    #[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
    #[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
    pub enum $name {
      $(
        $(#[$variant_attribute])*
        #[serde(rename = $spelling)]
        $variant,
      )+
    }

    impl $crate::section::key::EnvironmentKey for $name {
      const ALL: &'static [Self] = &[$(Self::$variant,)+];

      fn get_name(self) -> &'static str {
        match self {
          $(Self::$variant => $spelling,)+
        }
      }

      fn get_kind(self) -> $crate::section::key::EnvironmentValueKind {
        use $crate::section::key::EnvironmentValueKind::*;

        match self {
          $(Self::$variant => $kind,)+
        }
      }

      fn get_use(self, engine: xrf_engine_target::XrayEngine) -> $crate::section::key::EnvironmentKeyUse {
        use $crate::section::key::EnvironmentDefault::*;
        use $crate::section::key::EnvironmentKeyUse::*;

        match (self, engine) {
          $(
            (Self::$variant, xrf_engine_target::XrayEngine::Vanilla) => $vanilla,
            (Self::$variant, xrf_engine_target::XrayEngine::Extended) => $extended,
          )+
        }
      }
    }
  };
}

pub(crate) use declare_environment_keys;
