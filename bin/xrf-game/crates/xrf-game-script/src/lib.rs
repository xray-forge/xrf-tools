#![doc = include_str!("../README.md")]

pub(crate) mod api;
pub(crate) mod binder;
pub(crate) mod callback;
pub(crate) mod hooks;
pub(crate) mod module;
pub(crate) mod store;
pub(crate) mod value;

#[cfg(test)]
mod tests;

pub use crate::api::game_object_api::GameObjectApi;
pub use crate::api::script_context::ScriptContext;
pub use crate::binder::binder_update::BinderUpdate;
pub use crate::binder::script_binder::ScriptBinder;
pub use crate::callback::callback_kind::CallbackKind;
pub use crate::callback::callback_set::CallbackSet;
pub use crate::callback::script_callbacks::{ScriptCallback, ScriptCallbacks};
pub use crate::callback::script_event::ScriptEvent;
pub use crate::callback::script_object_event::ScriptObjectEvent;
pub use crate::hooks::before_hit_guards::BeforeHitGuard;
pub use crate::hooks::movement_listeners::MovementListener;
pub use crate::hooks::script_hooks::ScriptHooks;
pub use crate::module::script_function::ScriptFunction;
pub use crate::module::script_module::ScriptModule;
pub use crate::store::script_stores::ScriptStores;
pub use crate::value::named_store::NamedStore;
pub use crate::value::script_value::ScriptValue;
