/// Expands a crate's command domains into one module per domain, with `list_routes`, `list_surfaces` and
/// `list_job_kinds` for the whole crate.
///
/// A domain's module holds its plugin builder, dispatch handler, plugin name, Specta collection, bindings surface,
/// transport routes and job kinds. Invoke the macro in the crate that declares the domains, so its command paths and
/// `typescript-bindings` feature apply.
///
/// A job kind's wire name is the plugin name, a dot and the declared name (`archives.pack`). Its constant is exported
/// to the bindings, which share one module, so it must start with the domain's name (`ARCHIVES_JOB_PACK`).
#[macro_export]
macro_rules! define_runtime_domains {
  (
    $(
      $domain:ident => $plugin_name:literal {
        $($command_name:ident => $command_head:ident $(:: $command_tail:ident)*,)*
      }
      $(@raw {
        $($raw_name:ident ( $($raw_arg:ident : $raw_arg_type:literal),* $(,)? )
          => $raw_head:ident $(:: $raw_tail:ident)*,)*
      })?
      $(@bulk {
        $($route_name:ident ( $($route_arg:ident : $route_arg_type:literal),* $(,)? )
          => $route_head:ident $(:: $route_tail:ident)*,)*
      })?
      $(@jobs {
        $($(#[$job_meta:meta])* $job_name:ident => $job_wire:literal,)*
      })?
    )*
  ) => {
    $(
      pub mod $domain {
        use tauri::Runtime;
        use tauri::ipc::Invoke;

        pub const NAME: &str = $plugin_name;

        $($(
          $(#[$job_meta])*
          #[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
          pub const $job_name: $crate::jobs::JobKind =
            $crate::jobs::JobKind::new(concat!($plugin_name, ".", $job_wire));
        )*)?

        /// Job kinds of this domain, each with the name of its constant.
        pub const JOB_KINDS: &[(&str, $crate::jobs::JobKind)] = &[$($((stringify!($job_name), $job_name),)*)?];

        /// Raw commands of this domain with their TypeScript argument types, for the wrappers Specta cannot generate.
        #[cfg(feature = "typescript-bindings")]
        pub const RAW_COMMANDS: &[$crate::ipc::IpcDeclaration] = &[
          $($($crate::ipc::IpcDeclaration {
            name: stringify!($raw_name),
            arguments: &[$($crate::ipc::IpcArgument { name: stringify!($raw_arg), type_name: $raw_arg_type }),*],
          },)*)?
        ];

        /// Bulk routes of this domain with their TypeScript argument types, for the wrappers Specta cannot generate.
        #[cfg(feature = "typescript-bindings")]
        pub const BULK_ROUTES: &[$crate::ipc::IpcDeclaration] = &[
          $($($crate::ipc::IpcDeclaration {
            name: stringify!($route_name),
            arguments: &[$($crate::ipc::IpcArgument { name: stringify!($route_arg), type_name: $route_arg_type }),*],
          },)*)?
        ];

        /// Returns the routes this domain serves over the transport, at `<plugin>/<route>`.
        pub fn routes() -> Vec<$crate::transport::TransportRoute<tauri::AppHandle>> {
          vec![
            $($($crate::transport::TransportRoute::new(
              NAME,
              stringify!($route_name),
              $route_head $(:: $route_tail)*,
            ),)*)?
          ]
        }

        pub fn handler<R: Runtime>() -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
          tauri::generate_handler![
            $($command_head $(:: $command_tail)*,)*
            $($($raw_head $(:: $raw_tail)*,)*)?
          ]
        }

        /// Creates this domain's plugin builder, named and dispatching its commands.
        pub fn builder<R: Runtime>() -> tauri::plugin::Builder<R> {
          log::info!("Initialize plugin {NAME}");

          tauri::plugin::Builder::new(NAME).invoke_handler($crate::ipc::warn_on_unhandled_command(NAME, handler()))
        }

        #[cfg(feature = "typescript-bindings")]
        pub fn specta_builder<R: Runtime>() -> tauri_specta::Builder<R> {
          // Raw commands are absent here, because Specta cannot type a command that returns `tauri::ipc::Response`.
          // Tauri implements `IpcResponse` for every `Serialize`, so a local newtype conflicts, and `#[specta(remote)]`
          // breaks the orphan rule. Their wrappers are generated from `RAW_COMMANDS`.
          tauri_specta::Builder::new()
            .plugin_name(NAME)
            .error_handling(tauri_specta::ErrorHandlingMode::Throw)
            .commands(tauri_specta::collect_commands![$($command_head $(:: $command_tail)*),*])
            .disable_serde_phases()
            .dangerously_cast_bigints_to_number()
        }

        /// Returns this domain's commands, raw commands and routes, for generating the frontend's bindings.
        #[cfg(feature = "typescript-bindings")]
        pub fn surface<R: Runtime>() -> $crate::ipc::IpcCommandSurface<R> {
          $crate::ipc::IpcCommandSurface {
            name: NAME,
            builder: specta_builder(),
            raw: RAW_COMMANDS,
            bulk: BULK_ROUTES,
          }
        }
      }
    )*

    /// Returns every route of this crate's domains.
    pub fn list_routes() -> Vec<$crate::transport::TransportRoute<tauri::AppHandle>> {
      [$($domain::routes(),)*].into_iter().flatten().collect()
    }

    /// Returns the surface of every domain of this crate, for generating the frontend's bindings.
    #[cfg(feature = "typescript-bindings")]
    pub fn list_surfaces<R: tauri::Runtime>() -> Vec<$crate::ipc::IpcCommandSurface<R>> {
      vec![$($domain::surface(),)*]
    }

    /// Returns every job kind of this crate's domains, each with the name of its constant.
    pub fn list_job_kinds() -> Vec<(&'static str, $crate::jobs::JobKind)> {
      [$($domain::JOB_KINDS,)*].concat()
    }
  };
}
