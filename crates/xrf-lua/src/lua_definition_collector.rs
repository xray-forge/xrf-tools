use full_moon::ast::{
  Assignment, Ast, Call, Expression, Field, FunctionArgs, FunctionCall, FunctionDeclaration, FunctionName, Prefix,
  Suffix, Var,
};
use full_moon::visitors::Visitor;

use crate::lua_scope::LuaScope;
use crate::xray_lua_value::XrayLuaValue;

/// Collects the functions a script defines for others to call: non-local functions it declares or assigns to a plain
/// name, and names registered through xrf-engine's `extern(name, value)`.
///
/// X-Ray runs a script in the namespace its file names, so every non-local function lands there, one defined in a body
/// included. A name that an earlier `local` declares is still listed, so the list may hold too many names but never too
/// few.
#[derive(Default)]
pub(crate) struct LuaDefinitionCollector {
  /// Names of the non-local functions the script declares or assigns, in source order.
  pub(crate) global_functions: Vec<String>,
  /// Literal names passed to `extern` anywhere in the script, in source order.
  pub(crate) registered_names: Vec<String>,
}

impl LuaDefinitionCollector {
  /// Runtime function of xrf-engine that assigns a value to a dotted global path.
  const REGISTER_FUNCTION: &'static str = "extern";

  pub(crate) fn collect(ast: &Ast) -> Self {
    let mut collector: Self = Self::default();

    collector.visit_ast(ast);
    collector
  }
}

impl Visitor for LuaDefinitionCollector {
  /// Collects `function name()`; a method or a dotted name is a member of another table, not of the namespace.
  fn visit_function_declaration(&mut self, declaration: &FunctionDeclaration) {
    let name: &FunctionName = declaration.name();

    if name.method_name().is_none()
      && name.names().len() == 1
      && let Some(only) = name.names().iter().next()
    {
      self.global_functions.push(only.token().to_string());
    }
  }

  /// Collects each name of `name = function() end`.
  fn visit_assignment(&mut self, assignment: &Assignment) {
    for (variable, expression) in assignment.variables().iter().zip(assignment.expressions().iter()) {
      if let (Var::Name(name), Expression::Function(_)) = (variable, expression) {
        self.global_functions.push(name.token().to_string());
      }
    }
  }

  fn visit_function_call(&mut self, call: &FunctionCall) {
    let Prefix::Name(function) = call.prefix() else {
      return;
    };

    if function.token().to_string() != Self::REGISTER_FUNCTION {
      return;
    }

    let Some(Suffix::Call(Call::AnonymousCall(arguments))) = call.suffixes().next() else {
      return;
    };
    let FunctionArgs::Parentheses { arguments, .. } = arguments.as_ref() else {
      return;
    };

    let mut arguments = arguments.iter();
    let scope: LuaScope = LuaScope::default();

    // Only a literal name is known without running the script.
    let Some(name) = arguments
      .next()
      .map(|first| XrayLuaValue::of(first, &scope))
      .and_then(|name| name.as_string().map(str::to_owned))
    else {
      return;
    };

    // `extern(name, { member = ... })` also registers each member of the table.
    if let Some(Expression::TableConstructor(table)) = arguments.next() {
      for field in table.fields() {
        let member: Option<String> = match field {
          Field::NameKey { key, .. } => Some(key.token().to_string()),
          Field::ExpressionKey { key, .. } => XrayLuaValue::of(key, &scope).as_string().map(str::to_owned),
          _ => None,
        };

        self
          .registered_names
          .extend(member.map(|member| format!("{name}.{member}")));
      }
    }

    self.registered_names.push(name);
  }
}
