// Command domain of this crate as a token list. The application's build script includes this file to declare the inline
// plugin and its permissions, and `ipc` expands it into the runtime parts, so the file holds only the macro. Keep each
// wire name beside its Rust command path. `xrf-editor-core/src/ipc/domains.rs` describes the sections.
macro_rules! for_each_render_domain {
  ($consumer:ident) => {
    $consumer! {
      // Native viewports drawn into the window the page names, under its webview.
      render => "render" {
        attach_viewport => crate::commands::viewport::attach_viewport::render_attach_viewport,
        command_camera => crate::commands::camera::command_camera::render_command_camera,
        configure => crate::commands::renderer::configure::render_configure,
        describe_frame => crate::commands::queries::describe_frame::render_describe_frame,
        describe_libraries => crate::commands::renderer::describe_libraries::render_describe_libraries,
        describe_load => crate::commands::queries::describe_load::render_describe_load,
        describe_memory => crate::commands::renderer::describe_memory::render_describe_memory,
        describe_findings => crate::commands::queries::describe_findings::render_describe_findings,
        describe_texture_loads => crate::commands::queries::describe_texture_loads::render_describe_texture_loads,
        detach_viewport => crate::commands::viewport::detach_viewport::render_detach_viewport,
        retain => crate::commands::renderer::retain::render_retain,
        list_backends => crate::commands::renderer::list_backends::render_list_backends,
        listen_viewport => crate::commands::world::listen_viewport::render_listen_viewport,
        locate_spawn_object => crate::commands::queries::locate_spawn_object::render_locate_spawn_object,
        mark_profile => crate::commands::renderer::mark_profile::render_mark_profile,
        measure_surfaces => crate::commands::queries::measure_surfaces::render_measure_surfaces,
        pick => crate::commands::queries::pick::render_pick,
        pose_model => crate::commands::camera::pose_model::render_pose_model,
        play_ambient_effect => crate::commands::world::play_ambient_effect::render_play_ambient_effect,
        play_weather => crate::commands::world::play_weather::render_play_weather,
        play_weather_effect => crate::commands::world::play_weather_effect::render_play_weather_effect,
        release_retain => crate::commands::renderer::release_retain::render_release_retain,
        save_capture => crate::commands::viewport::save_capture::render_save_capture,
        seek_weather => crate::commands::world::seek_weather::render_seek_weather,
        send_input => crate::commands::camera::send_input::render_send_input,
        set_camera => crate::commands::camera::set_camera::render_set_camera,
        set_overlays => crate::commands::view::set_overlays::render_set_overlays,
        set_selection => crate::commands::view::set_selection::render_set_selection,
        set_view_options => crate::commands::view::set_view_options::render_set_view_options,
        set_viewport_layout => crate::commands::viewport::set_viewport_layout::render_set_viewport_layout,
        set_weather_control => crate::commands::world::set_weather_control::render_set_weather_control,
        set_world_toggles => crate::commands::world::set_world_toggles::render_set_world_toggles,
        step_clock => crate::commands::renderer::step_clock::render_step_clock,
        watch_device => crate::commands::renderer::watch_device::render_watch_device,
      }
    }
  };
}
