//! Plugins the application is assembled from.

use tauri::Runtime;
use tauri::plugin::TauriPlugin;
use xrf_editor_archives::plugin::ArchivesPlugin;
use xrf_editor_audio::plugin::AudioPlugin;
use xrf_editor_configs::plugin::ConfigsPlugin;
use xrf_editor_core::plugins::{AssetsPlugin, JobsPlugin, SessionsPlugin, TransportPlugin};
use xrf_editor_dialogs::plugin::DialogsPlugin;
use xrf_editor_externs::plugin::ExternsPlugin;
use xrf_editor_items::plugin::ItemsPlugin;
use xrf_editor_levels::plugin::LevelsPlugin;
use xrf_editor_render::plugin::RenderPlugin;
use xrf_editor_sprite_equipment::plugin::SpriteEquipmentPlugin;
use xrf_editor_system::plugin::SystemPlugin;
use xrf_editor_textures::plugin::TexturesPlugin;
use xrf_editor_translations::plugin::TranslationsPlugin;
use xrf_editor_visuals::plugin::VisualsPlugin;
use xrf_editor_xray_gamedata::plugin::XrayGamedataPlugin;
use xrf_editor_xray_spawn::plugin::XraySpawnPlugin;

/// Returns the plugins of the application in setup order.
///
/// Render and audio come first, since the setups of the domains use their state. Core's own plugins and every domain
/// follow.
pub(crate) fn domain_plugins<R: Runtime>() -> Vec<TauriPlugin<R>> {
  vec![
    RenderPlugin::init(),
    AudioPlugin::init(),
    AssetsPlugin::init(),
    ArchivesPlugin::init(),
    ConfigsPlugin::init(),
    DialogsPlugin::init(),
    ExternsPlugin::init(),
    ItemsPlugin::init(),
    JobsPlugin::init(),
    LevelsPlugin::init(),
    SessionsPlugin::init(),
    SpriteEquipmentPlugin::init(),
    SystemPlugin::init(),
    TexturesPlugin::init(),
    TranslationsPlugin::init(),
    TransportPlugin::init(),
    VisualsPlugin::init(),
    XrayGamedataPlugin::init(),
    XraySpawnPlugin::init(),
  ]
}
