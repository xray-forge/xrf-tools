use xrf_text::format_camel_case;

use crate::render::ModuleKind;

/// Command module of a plugin, and the names it declares, which the merged signatures import.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PluginModule<'a> {
  pub plugin: &'a str,
  pub kind: ModuleKind,
}

impl PluginModule<'_> {
  /// Returns the file stem, such as `archives`, `archives-raw` or `archives-bulk`.
  pub(crate) fn stem(&self) -> String {
    let suffix: &str = match self.kind {
      ModuleKind::Command => "",
      ModuleKind::RawCommand => "-raw",
      ModuleKind::BulkRoute => "-bulk",
    };

    format!("{}{suffix}", self.plugin)
  }

  /// Returns the name of the object of wrappers, such as `archivesBulkRoutes`.
  pub(crate) fn object(&self) -> String {
    format!("{}{}s", format_camel_case(self.plugin), self.subject())
  }

  /// Returns the name of the enum of wrapped names, such as `EArchivesBulkRoute`.
  pub(crate) fn enumeration(&self) -> String {
    format!("E{}{}", self.pascal(), self.subject())
  }

  /// Returns the name of the signatures interface, such as `IArchivesBulkRouteSignatures`.
  pub(crate) fn signatures(&self) -> String {
    format!("I{}{}Signatures", self.pascal(), self.subject())
  }

  /// Returns the runtime's helper type for one signature.
  pub(crate) fn signature_helper(&self) -> &'static str {
    match self.kind {
      ModuleKind::Command | ModuleKind::RawCommand => "IIpcCommandSignature",
      ModuleKind::BulkRoute => "IIpcBulkRouteSignature",
    }
  }

  /// Returns the wire name of a command as Tauri dispatches it, or of a route as the transport serves it.
  pub(crate) fn wire_name(&self, name: &str) -> String {
    match self.kind {
      ModuleKind::Command | ModuleKind::RawCommand => format!("plugin:{}|{name}", self.plugin),
      ModuleKind::BulkRoute => format!("{}/{name}", self.plugin),
    }
  }

  /// Returns the enum's doc.
  pub(crate) fn describe_enumeration(&self) -> String {
    match self.kind {
      ModuleKind::Command => format!("The wire name of every command of the `{}` plugin.", self.plugin),
      ModuleKind::RawCommand => format!("The wire name of every raw command of the `{}` plugin.", self.plugin),
      ModuleKind::BulkRoute => format!(
        "Every bulk route of the `{}` plugin, as the transport serves it.",
        self.plugin
      ),
    }
  }

  /// Returns the doc of the object of wrappers.
  pub(crate) fn describe_object(&self) -> &'static str {
    match self.kind {
      ModuleKind::Command => "Commands",
      ModuleKind::RawCommand => "Commands answering with raw bytes over IPC, which Specta cannot type.",
      ModuleKind::BulkRoute => "Routes answering with bytes over the loopback transport, which Specta never sees.",
    }
  }

  /// Returns the doc of the signatures interface.
  pub(crate) fn describe_signatures(&self) -> String {
    match self.kind {
      ModuleKind::Command => format!(
        "What each command of the `{}` plugin takes and resolves to, keyed by its wire name.",
        self.plugin
      ),
      ModuleKind::RawCommand => format!(
        "What each raw command of the `{}` plugin takes and resolves to, keyed by its wire name.",
        self.plugin
      ),
      ModuleKind::BulkRoute => format!(
        "What each bulk route of the `{}` plugin takes, keyed by its route.",
        self.plugin
      ),
    }
  }

  /// Returns the word the module's names use for the calls it wraps.
  fn subject(&self) -> &'static str {
    match self.kind {
      ModuleKind::Command => "Command",
      ModuleKind::RawCommand => "RawCommand",
      ModuleKind::BulkRoute => "BulkRoute",
    }
  }

  /// Returns the plugin name in Pascal case, such as `SpriteEquipment`.
  fn pascal(&self) -> String {
    let camel: String = format_camel_case(self.plugin);
    let mut characters = camel.chars();

    characters
      .next()
      .map(|first| first.to_uppercase().chain(characters).collect())
      .unwrap_or_default()
  }
}

#[cfg(test)]
mod tests {
  use super::PluginModule;
  use crate::render::ModuleKind;

  #[test]
  fn a_hyphenated_plugin_names_each_kind_of_module_and_its_symbols() {
    let list_names = |kind: ModuleKind| -> [String; 5] {
      let module: PluginModule<'_> = PluginModule {
        plugin: "sprite-equipment",
        kind,
      };

      [
        module.stem(),
        module.object(),
        module.enumeration(),
        module.signatures(),
        module.wire_name("open_set"),
      ]
    };

    assert_eq!(
      list_names(ModuleKind::Command),
      [
        "sprite-equipment",
        "spriteEquipmentCommands",
        "ESpriteEquipmentCommand",
        "ISpriteEquipmentCommandSignatures",
        "plugin:sprite-equipment|open_set"
      ]
    );
    assert_eq!(
      list_names(ModuleKind::RawCommand),
      [
        "sprite-equipment-raw",
        "spriteEquipmentRawCommands",
        "ESpriteEquipmentRawCommand",
        "ISpriteEquipmentRawCommandSignatures",
        "plugin:sprite-equipment|open_set"
      ]
    );
    assert_eq!(
      list_names(ModuleKind::BulkRoute),
      [
        "sprite-equipment-bulk",
        "spriteEquipmentBulkRoutes",
        "ESpriteEquipmentBulkRoute",
        "ISpriteEquipmentBulkRouteSignatures",
        "sprite-equipment/open_set"
      ]
    );
  }
}
