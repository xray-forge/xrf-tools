import { inject, Injectable } from "@wirestate/core";
import { BoundAction, Computed } from "@wirestate/mobx";
import { EMPTY_ARRAY } from "@xrf/collections";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { IKeybindCommand } from "@/core/commands";
import { parseChord } from "@/core/keybinds/lib/chord";
import { buildKeymap, IKeymap } from "@/core/keybinds/lib/keymap";
import { KEYMAP_ROOT_COMMANDS } from "@/core/keybinds/lib/keymap-root-commands";
import { HOME_SCREEN, IHomeScreen } from "@/core/routing/home-screen";
import { ShellToolService } from "@/core/routing/services/shell-tool.service";
import { IToolDescriptor } from "@/core/routing/tool";
import { jsonCodec, KEYBINDS_STORAGE_KEY, StoredValue } from "@/core/storage";

/**
 * Stored overrides: command id to the chords bound instead of the declared ones.
 */
type TKeybindOverrides = Readonly<Record<string, ReadonlyArray<string>>>;

/**
 * Service that owns the reachable commands and the chords bound to them.
 */
@Injectable()
export class KeymapService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  private readonly overrides: StoredValue<TKeybindOverrides> = new StoredValue(
    KEYBINDS_STORAGE_KEY,
    jsonCodec(KeymapService.readOverrides, KeymapService.writeOverrides)
  );

  public constructor(
    private readonly shellToolService: ShellToolService = inject(ShellToolService),
    private readonly rootCommands: ReadonlyArray<IKeybindCommand> = inject(KEYMAP_ROOT_COMMANDS),
    private readonly home: IHomeScreen = inject(HOME_SCREEN)
  ) {}

  /**
   * Reads the stored overrides, discarding only the unusable entries.
   *
   * @param stored - Parsed overrides, or `null` when none were stored.
   * @returns Usable overrides, or an empty map.
   */
  private static readOverrides(stored: unknown): TKeybindOverrides {
    if (stored === null || typeof stored !== "object" || Array.isArray(stored)) {
      return {};
    }

    const usable: Record<string, ReadonlyArray<string>> = {};

    for (const [id, chords] of Object.entries(stored as Record<string, unknown>)) {
      if (!Array.isArray(chords) || !chords.every((chord: unknown) => typeof chord === "string")) {
        Logger.warn("Discarding unusable keybind override:", id);

        continue;
      }

      try {
        for (const chord of chords) {
          parseChord(chord);
        }
      } catch (error: unknown) {
        Logger.warn("Discarding unusable keybind override:", id, error);

        continue;
      }

      usable[id] = chords;
    }

    return usable;
  }

  /**
   * Serializes the overrides.
   *
   * @param overrides - Overrides to store.
   * @returns The overrides as JSON, or null when there are none, which removes the key.
   */
  private static writeOverrides(overrides: TKeybindOverrides): Nullable<string> {
    return Object.keys(overrides).length > 0 ? JSON.stringify(overrides) : null;
  }

  /**
   * Every command reachable now: the root ones and those the open screen declares.
   */
  @Computed()
  public get commands(): ReadonlyArray<IKeybindCommand> {
    const byId: Map<string, IKeybindCommand> = new Map();
    const tool: Nullable<IToolDescriptor> = this.shellToolService.tool;
    const screen: ReadonlyArray<IKeybindCommand> = tool
      ? (tool.keybindCommands ?? EMPTY_ARRAY)
      : this.home.keybindCommands;

    for (const command of [...this.rootCommands, ...screen]) {
      byId.set(command.id, command);
    }

    return [...byId.values()];
  }

  /**
   * Keymap of the reachable commands with their effective chords.
   */
  @Computed()
  public get keymap(): IKeymap {
    return buildKeymap(this.commands, (command: IKeybindCommand) => this.getChords(command));
  }

  /**
   * Returns the chords a command currently has, override included.
   *
   * @param command - Command to resolve.
   * @returns Its effective chords.
   */
  public getChords(command: IKeybindCommand): ReadonlyArray<string> {
    return this.overrides.value[command.id] ?? command.chords;
  }

  /**
   * Returns a command's chords only while it is reachable.
   *
   * @param command - Command to resolve.
   * @returns Its effective chords, or none when the open screen does not declare it.
   */
  public getReachableChords(command: IKeybindCommand): ReadonlyArray<string> {
    return this.commands.some((it: IKeybindCommand) => it.id === command.id) ? this.getChords(command) : [];
  }

  /**
   * Binds a command to other chords, or restores its declared ones, and stores the choice.
   *
   * @param commandId - Command to rebind.
   * @param chords - Chords to bind, or null to restore the declared ones.
   */
  @BoundAction()
  public setChords(commandId: string, chords: Nullable<ReadonlyArray<string>>): void {
    const next: Record<string, ReadonlyArray<string>> = { ...this.overrides.value };

    if (chords === null) {
      delete next[commandId];
    } else {
      next[commandId] = [...chords];
    }

    this.overrides.set(next);
    this.log.info("Rebound command:", commandId, chords);
  }
}
