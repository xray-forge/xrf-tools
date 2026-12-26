use xrf_collections::HashSet;

use crate::xray_lua_binding::XrayLuaBinding;

/// Locals and parameters in scope at one point of a walk over a script, the innermost last.
#[derive(Debug, Default)]
pub(crate) struct LuaScope {
  /// Frames of the enclosing blocks, function bodies and loops, each with its declarations in order: name, byte
  /// position and binding.
  frames: Vec<Vec<(String, usize, XrayLuaBinding)>>,
  /// Byte positions of declarations that some assignment changes; the value read depends on the run order, which a walk
  /// in source order does not know.
  reassigned: HashSet<usize>,
}

impl LuaScope {
  /// Creates a scope where the declarations at `reassigned` have an unknown value.
  pub(crate) fn of_reassigned(reassigned: HashSet<usize>) -> Self {
    Self {
      frames: Vec::new(),
      reassigned,
    }
  }

  /// Enters a block, a function body or a loop.
  pub(crate) fn push(&mut self) {
    self.frames.push(Vec::new());
  }

  /// Leaves the innermost frame with everything it declared.
  pub(crate) fn pop(&mut self) {
    self.frames.pop();
  }

  /// Declares a name written at byte `at` in the innermost frame, shadowing earlier ones.
  pub(crate) fn bind(&mut self, name: String, at: usize, binding: XrayLuaBinding) {
    let binding: XrayLuaBinding = if self.reassigned.contains(&at) {
      XrayLuaBinding::Other
    } else {
      binding
    };

    if let Some(frame) = self.frames.last_mut() {
      frame.push((name, at, binding));
    }
  }

  /// Returns the binding of the innermost, latest declaration of a name, or `None` for a global.
  pub(crate) fn resolve(&self, name: &str) -> Option<&XrayLuaBinding> {
    self.find(name).map(|(_, _, binding)| binding)
  }

  /// Returns the byte position of the declaration a name refers to, or `None` for a global.
  pub(crate) fn resolve_declaration(&self, name: &str) -> Option<usize> {
    self.find(name).map(|(_, at, _)| *at)
  }

  fn find(&self, name: &str) -> Option<&(String, usize, XrayLuaBinding)> {
    self
      .frames
      .iter()
      .rev()
      .flat_map(|frame| frame.iter().rev())
      .find(|(declared, _, _)| declared == name)
  }
}
