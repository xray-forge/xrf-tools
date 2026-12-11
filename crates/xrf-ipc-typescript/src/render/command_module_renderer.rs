use std::collections::BTreeSet;

use xrf_error::{XrfError, XrfResult};

use crate::collected::{CommandParameter, SpectaCommand};
use crate::enumerations::Enumerations;
use crate::input::{IpcDeclaration, MirrorImports};
use crate::render::{CommandWrapper, ModuleKind, PluginModule, TypeOwnership};
use crate::typescript::TypeScriptSyntax;

/// Renders `commands/`: one module per Tauri plugin, its raw and bulk companions, and the signatures they all merge
/// into.
pub(crate) struct CommandModuleRenderer<'a> {
  pub ownership: &'a TypeOwnership<'a>,
  pub enumerations: &'a Enumerations,
  pub imports: &'a MirrorImports,
}

impl CommandModuleRenderer<'_> {
  /// Where Tauri's `Channel` is imported from, a transport handle the counted wrapper has no business in.
  const CHANNEL_IMPORT: &'static str = "import { Channel } from \"@tauri-apps/api/core\";\n";

  /// Renders a plugin's typed commands, each wrapper invoking its command by its enum member.
  ///
  /// `invoke` is the counted wrapper, not Tauri's own, imported here so every command, a later one too, is counted.
  ///
  /// # Errors
  ///
  /// On a plugin with no typed commands, and as [`Self::render_module`] fails.
  pub(crate) fn render_commands(&self, plugin: &str, commands: &[SpectaCommand]) -> XrfResult<String> {
    if commands.is_empty() {
      return Err(XrfError::invalid(format!(
        "Plugin `{plugin}` exports no typed commands, so its module would declare none"
      )));
    }

    let module: PluginModule<'_> = PluginModule {
      plugin,
      kind: ModuleKind::Command,
    };
    let wrappers: Vec<CommandWrapper> = commands
      .iter()
      .map(|command| {
        let payload: String = if command.parameters.is_empty() {
          String::new()
        } else {
          format!(", {{ {} }}", CommandWrapper::render_payload(&command.parameters))
        };

        CommandWrapper {
          name: command.name.clone(),
          docs: TypeScriptSyntax::normalize_doc_indentation(&TypeScriptSyntax::render_docs(
            &command.docs,
            command.deprecated.as_ref(),
            "  ",
          )),
          parameters: command.parameters.clone(),
          returns: "",
          call: format!(
            "__TAURI_INVOKE<{}>({}.{}{payload})",
            command.returns,
            module.enumeration(),
            CommandWrapper::member(&command.name)
          ),
        }
      })
      .collect();
    let channel: &str = if commands.iter().any(|command| command.uses_channel) {
      Self::CHANNEL_IMPORT
    } else {
      ""
    };

    self.render_module(
      module,
      &format!(
        "{channel}import {{ invoke as __TAURI_INVOKE }} from \"{}\";\n",
        self.imports.invoke()
      ),
      &wrappers,
    )
  }

  /// Renders a plugin's raw commands.
  ///
  /// Specta cannot collect a command returning `tauri::ipc::Response`, so these come from the registry, which carries
  /// each argument's TypeScript type for this reason. The return is always `ArrayBuffer`, as the raw response arrives.
  ///
  /// # Errors
  ///
  /// As [`Self::render_module`] fails.
  pub(crate) fn render_raw_commands(&self, plugin: &str, commands: &[IpcDeclaration]) -> XrfResult<String> {
    let module: PluginModule<'_> = PluginModule {
      plugin,
      kind: ModuleKind::RawCommand,
    };
    let wrappers: Vec<CommandWrapper> = Self::list_declared(commands, ": Promise<ArrayBuffer>", |name, payload| {
      format!(
        "invokeRaw({}.{}, {{ {payload} }})",
        module.enumeration(),
        CommandWrapper::member(name)
      )
    });

    self.render_module(
      module,
      &format!("import {{ invokeRaw }} from \"{}\";\n", self.imports.raw()),
      &wrappers,
    )
  }

  /// Renders a plugin's bulk routes.
  ///
  /// Specta never sees a route, so these come from the registry, as raw commands do. A wrapper answers the call as
  /// data, its route and arguments, so the page can fetch it or hand it to another thread to fetch.
  ///
  /// # Errors
  ///
  /// As [`Self::render_module`] fails.
  pub(crate) fn render_bulk_routes(&self, plugin: &str, routes: &[IpcDeclaration]) -> XrfResult<String> {
    let module: PluginModule<'_> = PluginModule {
      plugin,
      kind: ModuleKind::BulkRoute,
    };
    let wrappers: Vec<CommandWrapper> = Self::list_declared(routes, ": IBulkCall", |name, payload| {
      format!(
        "({{ args: {{ {payload} }}, route: {}.{} }})",
        module.enumeration(),
        CommandWrapper::member(name)
      )
    });

    self.render_module(
      module,
      &format!("import {{ IBulkCall }} from \"{}\";\n", self.imports.bulk()),
      &wrappers,
    )
  }

  /// Renders `signatures.ts`: every plugin's command signatures merged into one interface, and every plugin's bulk
  /// route signatures into another, so a test or a tool names any command by its enum and gets its types.
  pub(crate) fn render_signatures(&self, modules: &[PluginModule<'_>]) -> String {
    let (routes, commands): (Vec<&PluginModule<'_>>, Vec<&PluginModule<'_>>) =
      modules.iter().partition(|module| module.kind == ModuleKind::BulkRoute);
    let mut imports: Vec<String> = modules
      .iter()
      .map(|module| {
        format!(
          "import {{ {} }} from \"{}\";\n",
          module.signatures(),
          self.imports.command_module(&module.stem())
        )
      })
      .collect();

    imports.sort();

    format!(
      "{}\n\
       /** Every command any plugin answers, raw ones included, keyed by its wire name. */\n\
       export interface IIpcCommandSignatures{} {{}}\n\n\
       /** Every bulk route any plugin serves, keyed by its route. */\n\
       export interface IIpcBulkRouteSignatures{} {{}}\n",
      imports.concat(),
      Self::render_extends(&commands),
      Self::render_extends(&routes)
    )
  }

  /// Renders one module of wrappers: the enum naming what it wraps, the object of wrappers, and their signatures,
  /// importing the types the wrappers name from the modules declaring them, and the runtime as `runtime_imports` says.
  ///
  /// The object is named after the plugin, so no call site has to alias one of a dozen identical names. A signature is
  /// read off its wrapper in TypeScript, with its arguments named in order.
  ///
  /// # Errors
  ///
  /// When two wrappers fold to one enum member, the wrappers do not parse as TypeScript, or one names a type declared
  /// outside the workspace.
  fn render_module(
    &self,
    module: PluginModule<'_>,
    runtime_imports: &str,
    wrappers: &[CommandWrapper],
  ) -> XrfResult<String> {
    Self::ensure_distinct(module, wrappers)?;

    let enumeration: String = module.enumeration();
    let object: String = module.object();
    let mut members: String = String::new();
    let mut fields: String = String::new();
    let mut signatures: String = String::new();

    for wrapper in wrappers {
      let member: String = CommandWrapper::member(&wrapper.name);
      let arguments: Vec<String> = wrapper
        .parameters
        .iter()
        .map(|parameter| TypeScriptSyntax::render_string(&parameter.name))
        .collect();

      members.push_str(&format!("  {member} = \"{}\",\n", module.wire_name(&wrapper.name)));
      fields.push_str(&wrapper.render());
      signatures.push_str(&format!(
        "  [{enumeration}.{member}]: {}<typeof {object}.{}, [{}]>;\n",
        module.signature_helper(),
        CommandWrapper::key(&wrapper.name),
        arguments.join(", ")
      ));
    }

    let stem: String = module.stem();
    let declaration: String = self.enumerations.rewrite_parameters(
      &stem,
      &format!(
        "/** {} */\nexport const {object} = {{\n{fields}}};\n",
        module.describe_object()
      ),
    )?;
    let type_imports: String = self
      .ownership
      .render_imports(&self.ownership.find_references(&stem, &declaration)?);

    Ok(format!(
      "import {{ {} }} from \"{}\";\n{type_imports}{runtime_imports}\n\
       /** {} */\nexport enum {enumeration} {{\n{members}}}\n\n\
       {declaration}\n\
       /** {} */\nexport interface {} {{\n{signatures}}}\n",
      module.signature_helper(),
      self.imports.signature(),
      module.describe_enumeration(),
      module.describe_signatures(),
      module.signatures()
    ))
  }

  /// The wrappers of what a registry declares by hand, each answering `returns` through the expression `render_call`
  /// writes for its name and payload.
  fn list_declared(
    declarations: &[IpcDeclaration],
    returns: &'static str,
    render_call: impl Fn(&str, &str) -> String,
  ) -> Vec<CommandWrapper> {
    declarations
      .iter()
      .map(|declaration| {
        let parameters: Vec<CommandParameter> = declaration
          .arguments
          .iter()
          .map(|argument| CommandParameter {
            name: argument.name.to_string(),
            type_name: argument.type_name.to_string(),
          })
          .collect();

        CommandWrapper {
          name: declaration.name.to_string(),
          docs: String::new(),
          call: render_call(declaration.name, &CommandWrapper::render_payload(&parameters)),
          parameters,
          returns,
        }
      })
      .collect()
  }

  /// ` extends A, B` for the signatures of `modules`, nothing for none.
  fn render_extends(modules: &[&PluginModule<'_>]) -> String {
    if modules.is_empty() {
      return String::new();
    }

    let names: Vec<String> = modules.iter().map(|module| module.signatures()).collect();

    format!(" extends {}", names.join(", "))
  }

  /// Fails when two wrappers of one module fold to one enum member, which TypeScript would reject as a duplicate
  /// identifier only once the frontend compiles.
  fn ensure_distinct(module: PluginModule<'_>, wrappers: &[CommandWrapper]) -> XrfResult {
    let mut members: BTreeSet<String> = BTreeSet::new();

    for wrapper in wrappers {
      if !members.insert(CommandWrapper::member(&wrapper.name)) {
        return Err(XrfError::invalid(format!(
          "`{}` declares `{}` twice",
          module.stem(),
          wrapper.name
        )));
      }
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::borrow::Cow;

  use specta::Types;
  use xrf_error::XrfResult;

  use crate::collected::{CommandParameter, SpectaCommand};
  use crate::enumerations::Enumerations;
  use crate::input::{IpcArgument, IpcDeclaration, MirrorImports};
  use crate::render::{CommandModuleRenderer, ModuleKind, PluginModule, TypeOwnership};

  /// What `render` answers of a renderer with no types collected.
  fn render<T>(render: impl FnOnce(&CommandModuleRenderer<'_>) -> XrfResult<T>) -> XrfResult<T> {
    let types: Types = Types::default();
    let imports: MirrorImports = MirrorImports::new("#");
    let enumerations: Enumerations = Enumerations::resolve(&types, &types)?;
    let ownership: TypeOwnership<'_> = TypeOwnership::resolve(&types, &enumerations, &imports)?;

    render(&CommandModuleRenderer {
      ownership: &ownership,
      enumerations: &enumerations,
      imports: &imports,
    })
  }

  fn refusal(result: XrfResult<String>) -> String {
    result.err().map(|error| error.to_string()).unwrap_or_default()
  }

  /// The commands a fixture plugin exports.
  fn exported() -> Vec<SpectaCommand> {
    vec![
      SpectaCommand {
        name: String::from("open_thing"),
        docs: Cow::Borrowed(" Opens a thing."),
        deprecated: None,
        parameters: ["sessionId", "jobId"]
          .map(|name| CommandParameter {
            name: String::from(name),
            type_name: String::from("string"),
          })
          .to_vec(),
        returns: String::from("number"),
        uses_channel: false,
      },
      SpectaCommand {
        name: String::from("list_things"),
        docs: Cow::Borrowed(""),
        deprecated: None,
        parameters: Vec::new(),
        returns: String::from("string[]"),
        uses_channel: false,
      },
    ]
  }

  #[test]
  fn a_typed_module_names_its_commands_by_enum_and_declares_their_signatures() -> XrfResult {
    assert_eq!(
      render(|renderer| renderer.render_commands("fixture", &exported()))?,
      "import { IIpcCommandSignature } from \"#/signature\";\n\
       import { invoke as __TAURI_INVOKE } from \"#/invoke\";\n\n\
       /** The wire name of every command of the `fixture` plugin. */\n\
       export enum EFixtureCommand {\n  \
       OPEN_THING = \"plugin:fixture|open_thing\",\n  \
       LIST_THINGS = \"plugin:fixture|list_things\",\n\
       }\n\n\
       /** Commands */\n\
       export const fixtureCommands = {\n  \
       /** Opens a thing. */\n  \
       openThing: (sessionId: string, jobId: string) => __TAURI_INVOKE<number>(EFixtureCommand.OPEN_THING, { sessionId, jobId }),\n  \
       listThings: () => __TAURI_INVOKE<string[]>(EFixtureCommand.LIST_THINGS),\n\
       };\n\n\
       /** What each command of the `fixture` plugin takes and resolves to, keyed by its wire name. */\n\
       export interface IFixtureCommandSignatures {\n  \
       [EFixtureCommand.OPEN_THING]: IIpcCommandSignature<typeof fixtureCommands.openThing, [\"sessionId\", \"jobId\"]>;\n  \
       [EFixtureCommand.LIST_THINGS]: IIpcCommandSignature<typeof fixtureCommands.listThings, []>;\n\
       }\n"
    );

    Ok(())
  }

  #[test]
  fn a_module_whose_wrappers_carry_a_channel_imports_it_from_tauri() -> XrfResult {
    let mut commands: Vec<SpectaCommand> = exported();

    commands[1].uses_channel = true;

    assert!(
      render(|renderer| renderer.render_commands("fixture", &commands))?.contains(
        "import { Channel } from \"@tauri-apps/api/core\";\nimport { invoke as __TAURI_INVOKE } from \"#/invoke\";\n"
      )
    );

    Ok(())
  }

  #[test]
  fn a_raw_command_is_rendered_as_a_wrapper_invoking_it_raw() -> XrfResult {
    const COMMANDS: &[IpcDeclaration] = &[IpcDeclaration {
      name: "read_bytes",
      arguments: &[
        IpcArgument {
          name: "sessionId",
          type_name: "string",
        },
        IpcArgument {
          name: "length",
          type_name: "number",
        },
      ],
    }];

    assert_eq!(
      render(|renderer| renderer.render_raw_commands("fixture", COMMANDS))?,
      "import { IIpcCommandSignature } from \"#/signature\";\n\
       import { invokeRaw } from \"#/raw\";\n\n\
       /** The wire name of every raw command of the `fixture` plugin. */\n\
       export enum EFixtureRawCommand {\n  \
       READ_BYTES = \"plugin:fixture|read_bytes\",\n\
       }\n\n\
       /** Commands answering with raw bytes over IPC, which Specta cannot type. */\n\
       export const fixtureRawCommands = {\n  \
       readBytes: (sessionId: string, length: number): Promise<ArrayBuffer> => \
       invokeRaw(EFixtureRawCommand.READ_BYTES, { sessionId, length }),\n\
       };\n\n\
       /** What each raw command of the `fixture` plugin takes and resolves to, keyed by its wire name. */\n\
       export interface IFixtureRawCommandSignatures {\n  \
       [EFixtureRawCommand.READ_BYTES]: IIpcCommandSignature<typeof fixtureRawCommands.readBytes, [\"sessionId\", \"length\"]>;\n\
       }\n"
    );

    Ok(())
  }

  #[test]
  fn a_bulk_route_is_rendered_as_a_wrapper_answering_the_call() -> XrfResult {
    const ROUTES: &[IpcDeclaration] = &[IpcDeclaration {
      name: "read_bytes",
      arguments: &[IpcArgument {
        name: "length",
        type_name: "number",
      }],
    }];

    assert_eq!(
      render(|renderer| renderer.render_bulk_routes("fixture", ROUTES))?,
      "import { IIpcBulkRouteSignature } from \"#/signature\";\n\
       import { IBulkCall } from \"#/bulk/bulk-call\";\n\n\
       /** Every bulk route of the `fixture` plugin, as the transport serves it. */\n\
       export enum EFixtureBulkRoute {\n  \
       READ_BYTES = \"fixture/read_bytes\",\n\
       }\n\n\
       /** Routes answering with bytes over the loopback transport, which Specta never sees. */\n\
       export const fixtureBulkRoutes = {\n  \
       readBytes: (length: number): IBulkCall => ({ args: { length }, route: EFixtureBulkRoute.READ_BYTES }),\n\
       };\n\n\
       /** What each bulk route of the `fixture` plugin takes, keyed by its route. */\n\
       export interface IFixtureBulkRouteSignatures {\n  \
       [EFixtureBulkRoute.READ_BYTES]: IIpcBulkRouteSignature<typeof fixtureBulkRoutes.readBytes, [\"length\"]>;\n\
       }\n"
    );

    Ok(())
  }

  #[test]
  fn a_name_declared_twice_fails_rather_than_rendering_one_member_twice() {
    const ROUTE: IpcDeclaration = IpcDeclaration {
      name: "read_bytes",
      arguments: &[],
    };
    let mut commands: Vec<SpectaCommand> = exported();

    commands.push(commands[0].clone());

    let typed: String = refusal(render(|renderer| renderer.render_commands("fixture", &commands)));
    let bulk: String = refusal(render(|renderer| {
      renderer.render_bulk_routes("fixture", &[ROUTE, ROUTE])
    }));

    assert!(typed.contains("`fixture` declares `open_thing` twice"), "{typed}");
    assert!(bulk.contains("`fixture-bulk` declares `read_bytes` twice"), "{bulk}");
  }

  #[test]
  fn an_argument_type_that_is_no_typescript_fails_naming_its_module() {
    const ROUTE: IpcDeclaration = IpcDeclaration {
      name: "read_bytes",
      arguments: &[IpcArgument {
        name: "length",
        type_name: "Option<",
      }],
    };
    let error: String = refusal(render(|renderer| renderer.render_bulk_routes("fixture", &[ROUTE])));

    assert!(error.contains("Failed to parse TypeScript fixture-bulk:"), "{error}");
  }

  #[test]
  fn a_plugin_without_typed_commands_fails_rather_than_rendering_an_empty_module() {
    let error: String = refusal(render(|renderer| renderer.render_commands("fixture", &[])));

    assert!(error.contains("Plugin `fixture` exports no typed commands"), "{error}");
  }

  #[test]
  fn the_signatures_merge_every_plugin_s_modules() -> XrfResult {
    let modules: [PluginModule<'_>; 3] = [
      PluginModule {
        plugin: "jobs",
        kind: ModuleKind::Command,
      },
      PluginModule {
        plugin: "archives",
        kind: ModuleKind::Command,
      },
      PluginModule {
        plugin: "archives",
        kind: ModuleKind::BulkRoute,
      },
    ];

    assert_eq!(
      render(|renderer| Ok(renderer.render_signatures(&modules)))?,
      "import { IArchivesBulkRouteSignatures } from \"#/commands/archives-bulk\";\n\
       import { IArchivesCommandSignatures } from \"#/commands/archives\";\n\
       import { IJobsCommandSignatures } from \"#/commands/jobs\";\n\n\
       /** Every command any plugin answers, raw ones included, keyed by its wire name. */\n\
       export interface IIpcCommandSignatures extends IJobsCommandSignatures, IArchivesCommandSignatures {}\n\n\
       /** Every bulk route any plugin serves, keyed by its route. */\n\
       export interface IIpcBulkRouteSignatures extends IArchivesBulkRouteSignatures {}\n"
    );

    Ok(())
  }
}
