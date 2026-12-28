use xrf_game_wire::{GameLaunchDescription, GameLaunchOptionDescription};

/// Option as one command line takes it.
#[derive(Clone, Copy)]
struct TakenOption<'a> {
  verb: &'a str,
  option: &'a GameLaunchOptionDescription,
}

/// Option that several command lines take with one meaning.
pub(crate) struct GameLaunchSharedOption<'a> {
  pub option: &'a GameLaunchOptionDescription,
  /// Verbs that take it. The bare command line has an empty name.
  pub verbs: Vec<&'a str>,
}

impl<'a> GameLaunchSharedOption<'a> {
  /// Lists the shared options of `launch`, in the order the help first names them.
  ///
  /// An option that means something else to another verb is not among them.
  pub(crate) fn list(launch: &'a GameLaunchDescription) -> Vec<Self> {
    let bare = launch.options.iter().map(|option| TakenOption { verb: "", option });
    let verbs = launch.verbs.iter().flat_map(|verb| {
      verb.options.iter().map(|option| TakenOption {
        verb: &verb.name,
        option,
      })
    });
    let taken: Vec<TakenOption<'_>> = bare
      .chain(verbs)
      .filter(|taken| Self::is_documented(taken.option))
      .collect();
    let mut shared: Vec<Self> = Vec::new();

    for TakenOption { option, .. } in taken.iter().copied() {
      if shared.iter().any(|earlier| earlier.option.name == option.name) {
        continue;
      }

      let same_name: Vec<TakenOption<'_>> = taken
        .iter()
        .copied()
        .filter(|other| other.option.name == option.name)
        .collect();

      if same_name.len() > 1 && same_name.iter().all(|other| other.option == option) {
        shared.push(Self {
          option,
          verbs: same_name.iter().map(|other| other.verb).collect(),
        });
      }
    }

    shared
  }

  /// Returns whether the pages describe `option`: every program has `--help` and `--version`.
  pub(crate) fn is_documented(option: &GameLaunchOptionDescription) -> bool {
    !matches!(option.name.as_str(), "help" | "version")
  }
}
