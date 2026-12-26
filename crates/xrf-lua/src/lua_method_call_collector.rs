use std::ptr;

use full_moon::ast::{
  Assignment, Ast, Block, Call, Expression, FunctionArgs, FunctionBody, FunctionCall, FunctionDeclaration,
  FunctionName, GenericFor, LocalAssignment, LocalFunction, NumericFor, Parameter, Prefix, Repeat, Suffix, Var,
};
use full_moon::tokenizer::TokenReference;
use full_moon::visitors::Visitor;
use xrf_collections::HashSet;

use crate::lua_scope::LuaScope;
use crate::xray_lua_binding::XrayLuaBinding;
use crate::xray_lua_chained_call::XrayLuaChainedCall;
use crate::xray_lua_method_call::XrayLuaMethodCall;
use crate::xray_lua_value::XrayLuaValue;

/// Collects a script's method calls, reading each argument with the scope it is written in.
///
/// Scopes follow Lua: a block, a function body, a loop's body with its variables, and a `repeat` body whose locals its
/// `until` still sees. A local that any assignment changes reads as unknown everywhere.
#[derive(Default)]
pub(crate) struct LuaMethodCallCollector {
  method_calls: Vec<XrayLuaMethodCall>,
  scope: LuaScope,
  /// Named functions enclosing the walk, the innermost last.
  functions: Vec<String>,
  /// Byte positions of the declarations an assignment changes, found by the first walk.
  reassigned: HashSet<usize>,
  /// Bodies of the loops being entered, with the variables each declares there; the loop's bounds do not see them.
  loops: Vec<(*const Block, Vec<(String, usize)>)>,
  /// Bodies of the `repeat` loops being walked, whose frame stays open for the `until`.
  repeats: Vec<*const Block>,
  /// Position of the method name being declared, whose body binds `self` there.
  method: Option<usize>,
}

impl LuaMethodCallCollector {
  /// Returns every method call of a script, in source order.
  ///
  /// A first walk finds the locals that assignments change, and a second reads the calls.
  pub(crate) fn collect(ast: &Ast) -> Vec<XrayLuaMethodCall> {
    let mut first: Self = Self::default();

    first.visit_ast(ast);

    let mut collector: Self = Self {
      scope: LuaScope::of_reassigned(first.reassigned),
      ..Self::default()
    };

    collector.visit_ast(ast);
    collector.method_calls
  }

  /// Returns the byte position of a name token, which identifies its declaration.
  fn position(token: &TokenReference) -> usize {
    token.token().start_position().bytes()
  }

  /// Records that an assignment changes the declaration `name` refers to here.
  fn reassign(&mut self, name: &TokenReference) {
    if let Some(at) = self.scope.resolve_declaration(&name.token().to_string()) {
      self.reassigned.insert(at);
    }
  }

  /// Reads the arguments of one call, without running the script.
  fn arguments(&self, arguments: &FunctionArgs) -> Vec<XrayLuaValue> {
    match arguments {
      FunctionArgs::Parentheses { arguments, .. } => arguments
        .iter()
        .map(|argument| XrayLuaValue::of(argument, &self.scope))
        .collect(),
      // `shader:begin "name"` is a call written without parentheses.
      FunctionArgs::String(string) => vec![XrayLuaValue::of(&Expression::String(string.clone()), &self.scope)],
      _ => vec![XrayLuaValue::Other],
    }
  }
}

impl Visitor for LuaMethodCallCollector {
  fn visit_block(&mut self, block: &Block) {
    self.scope.push();

    // A loop's variables are declared in its body, after its bounds were read.
    if self.loops.last().is_some_and(|(body, _)| ptr::eq(*body, block))
      && let Some((_, variables)) = self.loops.pop()
    {
      for (name, at) in variables {
        self.scope.bind(name, at, XrayLuaBinding::Other);
      }
    }
  }

  fn visit_block_end(&mut self, block: &Block) {
    // A `repeat` body's locals are visible to its `until`, which is walked after the body.
    if self.repeats.last().is_some_and(|body| ptr::eq(*body, block)) {
      return;
    }

    self.scope.pop();
  }

  fn visit_repeat(&mut self, repeat: &Repeat) {
    self.repeats.push(ptr::from_ref(repeat.block()));
  }

  fn visit_repeat_end(&mut self, _: &Repeat) {
    self.repeats.pop();
    self.scope.pop();
  }

  fn visit_function_body(&mut self, body: &FunctionBody) {
    self.scope.push();

    // `function object:method()` is `function object.method(self)`, so its declared parameters come after `self`.
    let first: usize = match self.method.take() {
      Some(at) => {
        self
          .scope
          .bind(String::from("self"), at, XrayLuaBinding::Parameter { index: 0 });

        1
      }
      None => 0,
    };

    for (index, parameter) in body.parameters().iter().enumerate() {
      if let Parameter::Name(name) = parameter {
        self.scope.bind(
          name.token().to_string(),
          Self::position(name),
          XrayLuaBinding::Parameter { index: first + index },
        );
      }
    }
  }

  fn visit_function_body_end(&mut self, _: &FunctionBody) {
    self.scope.pop();
  }

  fn visit_numeric_for(&mut self, numeric_for: &NumericFor) {
    let variable: &TokenReference = numeric_for.index_variable();

    self.loops.push((
      ptr::from_ref(numeric_for.block()),
      vec![(variable.token().to_string(), Self::position(variable))],
    ));
  }

  fn visit_generic_for(&mut self, generic_for: &GenericFor) {
    self.loops.push((
      ptr::from_ref(generic_for.block()),
      generic_for
        .names()
        .iter()
        .map(|name| (name.token().to_string(), Self::position(name)))
        .collect(),
    ));
  }

  // Bound after the values are read, since `local x = x` reads the outer `x`.
  fn visit_local_assignment_end(&mut self, assignment: &LocalAssignment) {
    let values: Vec<XrayLuaBinding> = assignment
      .expressions()
      .iter()
      .map(|expression| XrayLuaBinding::from(&XrayLuaValue::of(expression, &self.scope)))
      .collect();

    for (index, name) in assignment.names().iter().enumerate() {
      self.scope.bind(
        name.token().to_string(),
        Self::position(name),
        values.get(index).cloned().unwrap_or(XrayLuaBinding::Other),
      );
    }
  }

  // Bound before the body, since a local function sees itself.
  fn visit_local_function(&mut self, function: &LocalFunction) {
    let name: String = function.name().token().to_string();

    self
      .scope
      .bind(name.clone(), Self::position(function.name()), XrayLuaBinding::Other);
    self.functions.push(name);
  }

  fn visit_local_function_end(&mut self, _: &LocalFunction) {
    self.functions.pop();
  }

  fn visit_assignment(&mut self, assignment: &Assignment) {
    for variable in assignment.variables() {
      if let Var::Name(name) = variable {
        self.reassign(name);
      }
    }
  }

  fn visit_function_declaration(&mut self, declaration: &FunctionDeclaration) {
    let name: &FunctionName = declaration.name();

    match name.method_name() {
      Some(method) => self.method = Some(Self::position(method)),
      // `function name()` assigns the local `name` where one is in scope.
      None if name.names().len() == 1 => {
        if let Some(only) = name.names().iter().next() {
          self.reassign(only);
        }
      }
      None => {}
    }

    self.functions.push(name.to_string().trim().to_owned());
  }

  fn visit_function_declaration_end(&mut self, _: &FunctionDeclaration) {
    self.functions.pop();
  }

  fn visit_function_call(&mut self, function_call: &FunctionCall) {
    let Prefix::Name(receiver) = function_call.prefix() else {
      return;
    };

    let mut suffixes = function_call.suffixes();

    let Some(Suffix::Call(Call::MethodCall(first))) = suffixes.next() else {
      return;
    };

    // Every call after the first is chained onto the result of the one before it, such as the states after a `begin`.
    let chained: Vec<XrayLuaChainedCall> = suffixes
      .filter_map(|suffix| match suffix {
        Suffix::Call(Call::MethodCall(call)) => Some(XrayLuaChainedCall::from_parts(
          call.name().token().to_string(),
          self.arguments(call.args()),
        )),
        _ => None,
      })
      .collect();
    self.method_calls.push(XrayLuaMethodCall::from_parts(
      first.name().token().start_position().line(),
      receiver.token().to_string(),
      first.name().token().to_string(),
      self.arguments(first.args()),
      chained,
      self.functions.last().cloned(),
    ));
  }
}
