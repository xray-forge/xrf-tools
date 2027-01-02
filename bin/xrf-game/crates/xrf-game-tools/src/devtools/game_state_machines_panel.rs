use std::time::{Duration, Instant};

use xrf_game_devtools::{
  DevtoolsAnswerAge, DevtoolsGraph, DevtoolsGraphEdge, DevtoolsGraphNode, DevtoolsPanel, DevtoolsStateMachines,
  DevtoolsStateMachinesPanel, DevtoolsTable, DevtoolsTableColumn,
};
use xrf_game_server::{
  GamePanelRead, GameQuestTargetReading, GameStateMachineListRead, GameStateMachineListReport, GameStateMachineListRow,
  GameStateMachineRead, GameStateMachineReading,
};

use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_source::GamePanelSource;

/// Game side of the state machine panel: the list and the picked state machine, each read at most four times a second
/// while open.
pub(crate) struct GameStateMachinesPanel {
  view: DevtoolsStateMachinesPanel,
  list: GamePanelRead<GameStateMachineListRead>,
  picked: GamePanelRead<GameStateMachineRead>,
  /// Read of the picked state machine.
  shown: Option<GameStateMachineRead>,
}

impl Default for GameStateMachinesPanel {
  fn default() -> Self {
    Self {
      view: DevtoolsStateMachinesPanel::default(),
      list: GamePanelRead::every(Self::PERIOD),
      picked: GamePanelRead::every(Self::PERIOD),
      shown: None,
    }
  }
}

impl GameStateMachinesPanel {
  /// Minimum gap between reads: four a second.
  const PERIOD: Duration = Duration::from_millis(250);

  /// Longest line of a condition. A longer one takes several rows, so it never widens the panel over the view.
  pub(crate) const LINE_CHARS: usize = 64;

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsStateMachinesPanel {
    &mut self.view
  }

  /// Returns the read of the state machine in `row`.
  fn pick(row: &GameStateMachineListRow) -> GameStateMachineRead {
    GameStateMachineRead {
      name: row.name.clone(),
      subject: row.subject.as_ref().map(|subject| subject.id),
    }
  }

  fn create_list(report: &GameStateMachineListReport) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("name"),
      DevtoolsTableColumn::text("quest"),
      DevtoolsTableColumn::text("state"),
      DevtoolsTableColumn::number("for s"),
      DevtoolsTableColumn::text("finished"),
    ]);

    for row in &report.state_machines {
      table.push(vec![
        row.describe_name(),
        String::from(if row.is_quest { "yes" } else { "" }),
        row.state.clone().unwrap_or_else(|| String::from("-")),
        row
          .in_state_s
          .map_or_else(|| String::from("-"), |time| format!("{time:.0}")),
        String::from(if row.is_finished { "yes" } else { "" }),
      ]);
    }

    table
  }

  /// Creates the graph of `reading`, down from its initial state. Transitions out of every state leave a node of their
  /// own, as editors of state machines draw them.
  fn create_graph(reading: &GameStateMachineReading) -> DevtoolsGraph {
    let mut nodes: Vec<DevtoolsGraphNode> = reading
      .states
      .iter()
      .map(|state| DevtoolsGraphNode {
        name: state.name.clone(),
        is_current: state.is_current,
        is_final: state.is_final,
      })
      .collect();

    // First, as the graph is laid out from there.
    nodes.sort_by_key(|node| node.name != reading.initial);

    if reading.transitions.iter().any(|transition| transition.from.is_none()) {
      nodes.push(DevtoolsGraphNode {
        name: String::from("any state"),
        ..DevtoolsGraphNode::default()
      });
    }

    let find = |name: &str| nodes.iter().position(|node| node.name == name);
    let edges: Vec<DevtoolsGraphEdge> = reading
      .transitions
      .iter()
      .zip(1..)
      .filter_map(|(transition, number)| {
        Some(DevtoolsGraphEdge {
          // Pushed last, so a state of that name does not take its place.
          from: transition.from.as_deref().map_or(Some(nodes.len() - 1), find)?,
          to: find(&transition.to)?,
          label: i32::to_string(&number),
          is_open: transition.is_waiting,
        })
      })
      .collect();

    DevtoolsGraph { nodes, edges }
  }

  /// Creates the rows of the objectives of the state that `reading` is in, or of its one target.
  pub(crate) fn create_objectives(reading: &GameStateMachineReading) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("objective"),
      DevtoolsTableColumn::text("done"),
      DevtoolsTableColumn::text("target"),
      DevtoolsTableColumn::text("completed"),
      DevtoolsTableColumn::text("still"),
    ]);
    let describe = |target: &Option<GameQuestTargetReading>| -> String {
      target
        .as_ref()
        .map_or_else(|| String::from("-"), GameQuestTargetReading::describe)
    };

    for state in reading.states.iter().filter(|state| state.is_current) {
      if state.target.is_some() {
        table.push(vec![
          state.name.clone(),
          String::new(),
          describe(&state.target),
          String::new(),
          String::new(),
        ]);
      }

      for objective in &state.objectives {
        let needs: Vec<String> = Self::wrap(&objective.completion.describe_need());
        let missing: Vec<String> = objective.completion.list_missing();

        for line in 0..needs.len().max(missing.len()) {
          let mut row: Vec<String> = if line == 0 {
            vec![
              objective.name.clone(),
              String::from(if objective.is_done { "yes" } else { "" }),
              describe(&objective.target),
            ]
          } else {
            vec![String::new(); 3]
          };

          row.extend([&needs, &missing].map(|lines| lines.get(line).cloned().unwrap_or_default()));
          table.push(row);
        }
      }
    }

    table
  }

  /// Creates the rows of what the transitions of `reading` still lack, one a term.
  pub(crate) fn create_missing(reading: &GameStateMachineReading) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::number("#"),
      DevtoolsTableColumn::text("still"),
    ]);

    for (transition, number) in reading.transitions.iter().zip(1..) {
      for missing in transition.list_missing() {
        table.push(vec![i32::to_string(&number), missing]);
      }
    }

    table
  }

  pub(crate) fn create_transitions(reading: &GameStateMachineReading) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::number("#"),
      DevtoolsTableColumn::text("name"),
      DevtoolsTableColumn::text("to"),
      DevtoolsTableColumn::text("taken"),
      DevtoolsTableColumn::text("rewards"),
    ]);

    for (transition, number) in reading.transitions.iter().zip(1..) {
      let needs: Vec<String> = Self::wrap(&transition.describe_need());

      let rewards: Vec<String> = transition
        .rewards
        .iter()
        .flat_map(|reward| Self::wrap(reward))
        .collect();

      for line in 0..needs.len().max(rewards.len()) {
        let mut row: Vec<String> = if line == 0 {
          vec![i32::to_string(&number), transition.name.clone(), transition.to.clone()]
        } else {
          vec![String::new(); 3]
        };

        row.extend([&needs, &rewards].map(|lines| lines.get(line).cloned().unwrap_or_default()));
        table.push(row);
      }
    }

    table
  }

  /// Splits `text` between words into lines of at most [`Self::LINE_CHARS`]. A longer word keeps a line of its own.
  fn wrap(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();

    for word in text.split(' ') {
      match lines.last_mut() {
        Some(line) if line.chars().count() + 1 + word.chars().count() <= Self::LINE_CHARS => {
          line.push(' ');
          line.push_str(word);
        }
        _ => lines.push(String::from(word)),
      }
    }

    lines
  }
}

impl GamePanelSource for GameStateMachinesPanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.get_view_mut()
  }

  /// Shows the arrived reads and requests the next when due and a game runs.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let now: Instant = context.now;
    let shown: &mut DevtoolsStateMachines = self.view.get_state_machines_mut();

    if let Some(row) = shown.take_picked()
      && let Some(row) = self.list.get_report().and_then(|report| report.state_machines.get(row))
      && let read = Self::pick(row)
      && self.shown.as_ref() != Some(&read)
    {
      shown.title = Some(format!("{}: waiting for the game", row.describe_name()));
      shown.graph = DevtoolsGraph::default();
      shown.objectives = DevtoolsTable::default();
      shown.missing = DevtoolsTable::default();
      shown.transitions = DevtoolsTable::default();
      self.shown = Some(read.clone());

      // The pending read may be of the one picked before.
      if let Some(game_loop) = context.game_loop {
        self.picked.ask(game_loop, read, now);
      }
    }

    if self.list.poll(now)
      && let Some(report) = self.list.get_report()
    {
      shown.list = Self::create_list(report);
    }

    if self.picked.poll(now)
      && let Some(report) = self.picked.get_report()
    {
      match report {
        Ok(reading) => {
          shown.title = Some(reading.row.describe_title());
          shown.graph = Self::create_graph(reading);
          shown.objectives = Self::create_objectives(reading);
          shown.missing = Self::create_missing(reading);
          shown.transitions = Self::create_transitions(reading);
        }
        // Another game may have other state machines.
        Err(error) => {
          shown.title = Some(error.to_string());
          shown.graph = DevtoolsGraph::default();
          shown.objectives = DevtoolsTable::default();
          shown.missing = DevtoolsTable::default();
          shown.transitions = DevtoolsTable::default();
        }
      }
    }

    if let Some(game_loop) = context.game_loop {
      let read: GameStateMachineListRead = GameStateMachineListRead {
        is_of_quests: false,
        text: None,
        rows: GameStateMachineListRead::ROWS,
      };

      self.list.ask_if_due(game_loop, read, now);

      if let Some(read) = self.shown.clone() {
        self.picked.ask_if_due(game_loop, read, now);
      }
    }

    shown.answer = if self.list.is_lost() {
      DevtoolsAnswerAge::Lost
    } else {
      self
        .list
        .get_age(now)
        .map_or(DevtoolsAnswerAge::Waiting, |age| DevtoolsAnswerAge::Answered { age })
    };
  }

  /// Drops the reads in flight.
  fn shut(&mut self) {
    self.list.let_go();
    self.picked.let_go();
  }
}
