import { Injectable } from "@wirestate/core";
import { BoundAction, Observable } from "@wirestate/mobx";

import { KeybindCommand } from "@/core/commands";
import { OPEN_SETTINGS_KEYBIND_COMMAND } from "@/core/settings-dialog/commands";
import { ESettingsSection } from "@/core/settings-dialog/lib/settings-section";

/**
 * Service that holds whether the settings dialog is open and its section.
 */
@Injectable()
export class SettingsDialogService {
  @Observable()
  public isOpen: boolean = false;

  /** Section shown, kept between openings. */
  @Observable()
  public section: ESettingsSection = ESettingsSection.GENERAL;

  /**
   * Opens the dialog at its last section.
   */
  @KeybindCommand(OPEN_SETTINGS_KEYBIND_COMMAND)
  @BoundAction()
  public open(): void {
    this.isOpen = true;
  }

  /**
   * Opens the dialog at a section.
   *
   * @param section - Section to show.
   */
  @BoundAction()
  public openSection(section: ESettingsSection): void {
    this.section = section;
    this.isOpen = true;
  }

  /**
   * Switches the dialog to another section.
   *
   * @param section - Section to show.
   */
  @BoundAction()
  public setSection(section: ESettingsSection): void {
    this.section = section;
  }

  @BoundAction()
  public close(): void {
    this.isOpen = false;
  }
}
