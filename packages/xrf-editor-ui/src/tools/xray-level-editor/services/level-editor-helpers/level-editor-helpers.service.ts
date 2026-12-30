import { Injectable } from "@wirestate/core";
import { BoundAction, Computed } from "@wirestate/mobx";
import { Logger } from "@xrf/logging";

import {
  booleanCodec,
  jsonCodec,
  LEVEL_EDITOR_COLLISION_STORAGE_KEY,
  LEVEL_EDITOR_EDITOR_ONLY_STORAGE_KEY,
  LEVEL_EDITOR_HELPERS_STORAGE_KEY,
  StoredValue,
} from "@/core/storage";
import {
  ILevelEditorHelperOptions,
  ILevelEditorHelperToolChange,
  toLevelEditorHelperOptions,
} from "@/tools/xray-level-editor/lib/helpers/level-editor-helper-options";

/**
 * Switches of the Show popover: helpers, collision surfaces and marker-textured surfaces.
 *
 * They are stored preferences, separate from the level viewer's.
 */
@Injectable()
export class LevelEditorHelpersService {
  public readonly log: Logger = new Logger(__MODULE_NAME__);

  private readonly stored: StoredValue<ILevelEditorHelperOptions> = new StoredValue(
    LEVEL_EDITOR_HELPERS_STORAGE_KEY,
    jsonCodec(toLevelEditorHelperOptions)
  );

  /** Off by default, as in the game, since a tree's hull or an invisible wall covers what is behind it. */
  private readonly storedCollision: StoredValue<boolean> = new StoredValue(
    LEVEL_EDITOR_COLLISION_STORAGE_KEY,
    booleanCodec(false)
  );

  /** Off by default, as in the game, since a sun blocker or an occluder covers what is behind it. */
  private readonly storedEditorOnly: StoredValue<boolean> = new StoredValue(
    LEVEL_EDITOR_EDITOR_ONLY_STORAGE_KEY,
    booleanCodec(false)
  );

  @Computed()
  public get helpers(): ILevelEditorHelperOptions {
    return this.stored.value;
  }

  /**
   * Whether surfaces that the compiler shader hides in the game, used only for collision or shadows, are drawn.
   */
  @Computed()
  public get isCollisionShown(): boolean {
    return this.storedCollision.value;
  }

  /**
   * Whether surfaces with the SDK's marker textures, which the game does not show, are drawn.
   */
  @Computed()
  public get isEditorOnlyShown(): boolean {
    return this.storedEditorOnly.value;
  }

  /**
   * Toggles the helpers' main switch, keeping each tool's switch.
   */
  @BoundAction()
  public toggleHelpers(): void {
    this.stored.set({ ...this.helpers, isShown: !this.helpers.isShown });
  }

  @BoundAction()
  public toggleCollision(): void {
    this.storedCollision.set(!this.isCollisionShown);
  }

  @BoundAction()
  public toggleEditorOnly(): void {
    this.storedEditorOnly.set(!this.isEditorOnlyShown);
  }

  /**
   * Switches the helpers of one tool, which are drawn only while the main switch is on.
   */
  @BoundAction()
  public setHelperTool(change: ILevelEditorHelperToolChange): void {
    const { tool, isOn } = change;

    this.stored.set({ ...this.helpers, tools: { ...this.helpers.tools, [tool]: isOn } });
  }
}
