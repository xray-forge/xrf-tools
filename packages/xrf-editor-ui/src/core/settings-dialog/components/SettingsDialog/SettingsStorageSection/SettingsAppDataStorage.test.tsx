import { beforeEach, describe, expect, it, jest } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";
import { ESystemCommand } from "@xrf/ipc/commands/system";
import { mockIpcCommands, resetMockInvoke } from "@xrf/ipc/testing";
import { AppCacheEviction, DEFAULT_APP_CACHE_POLICY } from "@xrf/ipc/types/xrf-cache";
import { EditorStorageUsage, EEditorStorageKind } from "@xrf/ipc/types/xrf-editor-system";

import { describeLastUse } from "@/core/settings/lib/editor-storage";
import { SettingsAppDataStorage } from "@/core/settings-dialog/components/SettingsDialog/SettingsStorageSection/SettingsAppDataStorage";
import { clearLocalStorage } from "@/core/storage";
import { renderWithProviders } from "@/fixtures/utils/render";

const DAY_MS: number = 24 * 60 * 60 * 1000;

/**
 * @param cached - Bytes of the renderer's cache, in as many files as there are hundreds of bytes.
 * @returns The application's directory holding them, a log, its preferences and a screenshot.
 */
function mockUsage(cached: number): EditorStorageUsage {
  const now: number = Date.now();

  return {
    areas: [
      {
        bytes: cached,
        files: cached / 100,
        kind: EEditorStorageKind.RENDERER_CACHE,
        lastUsed: cached ? now - DAY_MS * 3 : null,
      },
      { bytes: 0, files: 0, kind: EEditorStorageKind.OTHER_CACHES, lastUsed: null },
      { bytes: 30, files: 1, kind: EEditorStorageKind.LOGS, lastUsed: now },
      { bytes: 2, files: 1, kind: EEditorStorageKind.PREFERENCES, lastUsed: now },
      { bytes: 50, files: 1, kind: EEditorStorageKind.SAVED_FILES, lastUsed: now },
      { bytes: 0, files: 0, kind: EEditorStorageKind.OTHER, lastUsed: null },
    ],
    bytes: cached + 82,
    root: "C:\\xrf\\appdata",
  };
}

describe("SettingsAppDataStorage", () => {
  beforeEach(() => {
    resetMockInvoke();
    clearLocalStorage();
  });

  it("lists what the application keeps on disk and clears the renderer's cache, measuring again", async () => {
    let kept: number = 400;
    const clear = jest.fn((_: unknown) => {
      kept = 0;

      return null;
    });

    mockIpcCommands({
      [ESystemCommand.GET_EDITOR_STORAGE]: () => mockUsage(kept),
      [ESystemCommand.CLEAR_EDITOR_STORAGE]: clear,
    });

    const { findByText, getAllByRole, getByRole, queryByRole } = renderWithProviders(<SettingsAppDataStorage />);

    expect(await findByText("Renderer cache")).toBeInTheDocument();
    expect(await findByText("4 files")).toBeInTheDocument();
    expect(await findByText("used 3 days ago")).toBeInTheDocument();
    expect(await findByText("Saved files")).toBeInTheDocument();
    // Only the renderer's cache is offered to clear; the saved files only to show.
    expect(getAllByRole("button", { name: "Clear" })).toHaveLength(1);
    expect(getByRole("button", { name: "Show" })).toBeInTheDocument();

    await userEvent.click(getByRole("button", { name: "Clear" }));
    await userEvent.click(getByRole("button", { name: "Clear" }));

    expect(clear).toHaveBeenCalledWith({ kind: EEditorStorageKind.RENDERER_CACHE });
    // Measured again: the log, the preferences and the screenshot alone.
    expect(await findByText("82 B")).toBeInTheDocument();
    expect(queryByRole("button", { name: "Clear" })).not.toBeInTheDocument();
  });

  it("prunes the caches now by the limits set here, and says what it removed", async () => {
    const prune = jest.fn((_: unknown): AppCacheEviction => ({
      isDone: true,
      keptBytes: 100,
      keptEntries: 1,
      removedBytes: 300,
      removedEntries: 3,
    }));

    mockIpcCommands({
      [ESystemCommand.GET_EDITOR_STORAGE]: () => mockUsage(400),
      [ESystemCommand.PRUNE_APP_CACHE]: prune,
    });

    const { findByText, getByRole } = renderWithProviders(<SettingsAppDataStorage />);

    await userEvent.click(getByRole("button", { name: "Tidy now" }));

    expect(prune).toHaveBeenCalledWith({ isForced: true, policy: DEFAULT_APP_CACHE_POLICY });
    expect(await findByText("Removed 3 unused, 300 B; kept 100 B.")).toBeInTheDocument();
  });

  it("says how long ago a kind was last used, by the day", () => {
    const now: number = Date.UTC(2026, 9, 30, 12);

    expect(describeLastUse(null, now)).toBe("");
    expect(describeLastUse(now - 1000, now)).toBe("used today");
    expect(describeLastUse(now - DAY_MS, now)).toBe("used yesterday");
    expect(describeLastUse(now - DAY_MS * 9, now)).toBe("used 9 days ago");
  });
});
