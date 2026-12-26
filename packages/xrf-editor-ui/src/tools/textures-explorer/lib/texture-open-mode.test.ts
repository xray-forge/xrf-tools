import { describe, expect, it, jest } from "@jest/globals";

import {
  ETextureOpenMode,
  getTextureOpenMode,
  ITextureOpenModeDescriptor,
  ITextureOpenSession,
  TEXTURE_OPEN_MODES,
} from "./texture-open-mode";

const PATH: string = "C:\\gamedata";
const ASSET_ROOT: string = "C:\\Games\\stalker";

function mockSession(): ITextureOpenSession & {
  calls: Array<string>;
} {
  const calls: Array<string> = [];

  return {
    assetRoot: ASSET_ROOT,
    calls,
    catalogService: {
      close: jest.fn(() => void calls.push("close")),
      openLooseDirectory: jest.fn(() => void calls.push("openLooseDirectory")),
      openRoot: jest.fn(() => void calls.push("openRoot")),
    },
    selectionService: {
      openFile: jest.fn(() => void calls.push("openFile")),
      setAssetRoot: jest.fn(() => void calls.push("setAssetRoot")),
    },
  } as unknown as ITextureOpenSession & { calls: Array<string> };
}

describe("TEXTURE_OPEN_MODES", () => {
  it("offers every way in exactly once, in toggle order", () => {
    expect(TEXTURE_OPEN_MODES.map((it: ITextureOpenModeDescriptor) => it.id)).toEqual([
      ETextureOpenMode.GAME,
      ETextureOpenMode.DIRECTORY,
      ETextureOpenMode.LOOSE_DIRECTORY,
      ETextureOpenMode.TEXTURE,
    ]);
  });

  it("says what each mode reads and what its button does", () => {
    // A missing text would leave a blank label or description in the form.
    for (const mode of TEXTURE_OPEN_MODES) {
      expect(mode.label).toBeTruthy();
      expect(mode.description).toBeTruthy();
      expect(mode.submitLabel).toBeTruthy();
      expect(mode.field.label).toBeTruthy();
      expect(mode.field.description).toBeTruthy();
    }
  });

  it("browses a game tree by its roots", async () => {
    const session = mockSession();

    await getTextureOpenMode(ETextureOpenMode.DIRECTORY).open(PATH, session);

    // The extra root is listed too, so a mod tree is merged with the tree behind it.
    expect(session.calls).toEqual(["setAssetRoot", "openRoot"]);
    expect(session.catalogService.openRoot).toHaveBeenCalledWith(PATH, ASSET_ROOT);
  });

  it("browses a game directory the same way, because the mount is what tells the two apart", async () => {
    const session = mockSession();

    await getTextureOpenMode(ETextureOpenMode.GAME).open(PATH, session);

    expect(session.calls).toEqual(["setAssetRoot", "openRoot"]);
    expect(session.catalogService.openRoot).toHaveBeenCalledWith(PATH, ASSET_ROOT);
  });

  it("offers a probe on the modes taking a root and on no other", () => {
    // A loose directory does not have to be game data, so probing it would say nothing useful.
    expect(
      TEXTURE_OPEN_MODES.filter((it: ITextureOpenModeDescriptor) => it.isRootProbed).map(
        (it: ITextureOpenModeDescriptor) => it.id
      )
    ).toEqual([ETextureOpenMode.GAME, ETextureOpenMode.DIRECTORY]);
  });

  it("browses a loose directory by its path", async () => {
    const session = mockSession();

    await getTextureOpenMode(ETextureOpenMode.LOOSE_DIRECTORY).open(PATH, session);

    // The selection receives the extra root, so a loose descriptor can find its bump pair, while the listing keeps to
    // the directory.
    expect(session.calls).toEqual(["setAssetRoot", "openLooseDirectory"]);
    expect(session.catalogService.openLooseDirectory).toHaveBeenCalledWith(PATH);
  });

  it("closes the browsed session before opening one texture on its own", async () => {
    // The browsed session closes first, or its tree would stay beside a texture that is not in it.
    const session = mockSession();

    await getTextureOpenMode(ETextureOpenMode.TEXTURE).open(PATH, session);

    expect(session.calls).toEqual(["close", "setAssetRoot", "openFile"]);
  });
});
