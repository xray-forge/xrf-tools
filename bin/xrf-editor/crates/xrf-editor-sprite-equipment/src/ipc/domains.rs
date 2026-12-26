// Command domain of this crate as a token list. The application's build script includes this file to declare the inline
// plugin and its permissions, and `ipc` expands it into the runtime parts, so the file holds only the macro. Keep each
// wire name beside its Rust command path. `xrf-editor-core/src/ipc/domains.rs` describes the sections.
macro_rules! for_each_sprite_equipment_domain {
  ($consumer:ident) => {
    $consumer! {
      sprite_equipment => "sprite-equipment" {
        close_draft => crate::commands::close_draft::sprite_equipment_close_draft,
        close_pictures => crate::commands::close_pictures::sprite_equipment_close_pictures,
        close_sprite => crate::commands::close_sprite::sprite_equipment_close_sprite,
        compose_sprite => crate::commands::compose_sprite::sprite_equipment_compose_sprite,
        copy_picture => crate::commands::copy_picture::sprite_equipment_copy_picture,
        open_sprite => crate::commands::open_sprite::sprite_equipment_open_sprite,
        pack_sprite => crate::commands::pack_sprite::sprite_equipment_pack_sprite,
        paste_picture => crate::commands::paste_picture::sprite_equipment_paste_picture,
        read_items => crate::commands::read_items::sprite_equipment_read_items,
        redraw_draft => crate::commands::redraw_draft::sprite_equipment_redraw_draft,
        reload_sprite => crate::commands::reload_sprite::sprite_equipment_reload_sprite,
        restore_sprite => crate::commands::restore_sprite::sprite_equipment_restore_sprite,
        save_items => crate::commands::save_items::sprite_equipment_save_items,
        save_sheet_as => crate::commands::save_sheet_as::sprite_equipment_save_sheet_as,
      }
      @bulk {
        read_draft_image(sessionId: "SessionId", imageId: "ContentId") => crate::routes::read_draft_image::sprite_equipment_read_draft_image,
        read_pasted_picture(sessionId: "SessionId") => crate::routes::read_pasted_picture::sprite_equipment_read_pasted_picture,
        read_preview(sessionId: "SessionId") => crate::routes::read_preview::sprite_equipment_read_preview,
      }
      @jobs {
        /// Composing an equipment sprite sheet from its items, with their models rendered.
        SPRITE_EQUIPMENT_JOB_COMPOSE => "compose",
        /// Packing loose inventory icons into an equipment sprite sheet.
        SPRITE_EQUIPMENT_JOB_PACK => "pack",
      }
    }
  };
}
