import { describe, expect, it } from "@jest/globals";
import { ELtxInventoryRole, LtxInventoryFile, LtxInventoryRole } from "@xrf/ipc/types/xrf-ltx-inspect";
import { ITreeNode } from "@xrf/ui/tree";

import { decorateConfigIcon } from "@/tools/configs-explorer/components/ConfigsMenu/ConfigsMenu.utils";

function mockFileOf(role: LtxInventoryRole): LtxInventoryFile {
  return { includedBy: [], isPhysical: true, path: "configs\\items\\w_ak74.ltx", role, source: "gamedata" };
}

function mockNodeOf(payload?: LtxInventoryFile): ITreeNode<LtxInventoryFile> {
  return { id: "file:configs\\items\\w_ak74.ltx", label: "w_ak74.ltx", payload };
}

describe("decorateConfigIcon", () => {
  it("should tell the three roles worth stopping on apart", () => {
    // The theme's secondary and info colours are nearly the same light blue, so a scheme and a patch must not use both.
    expect(decorateConfigIcon(mockNodeOf(mockFileOf({ kind: ELtxInventoryRole.ENTRY_POINT })))?.color).toBe(
      "primary.main"
    );
    expect(decorateConfigIcon(mockNodeOf(mockFileOf({ kind: ELtxInventoryRole.SCHEME_FILE })))?.color).toBe(
      "secondary.main"
    );
    expect(decorateConfigIcon(mockNodeOf(mockFileOf({ kind: ELtxInventoryRole.ATTACHMENT })))?.color).toBe(
      "success.main"
    );
  });

  it("should say what each tint means, since a colour on its own says nothing", () => {
    expect(decorateConfigIcon(mockNodeOf(mockFileOf({ kind: ELtxInventoryRole.ENTRY_POINT })))?.title).toContain(
      "Entry point"
    );
    expect(decorateConfigIcon(mockNodeOf(mockFileOf({ kind: ELtxInventoryRole.SCHEME_FILE })))?.title).toContain(
      "Scheme"
    );
    expect(decorateConfigIcon(mockNodeOf(mockFileOf({ kind: ELtxInventoryRole.ATTACHMENT })))?.title).toContain(
      "Patch"
    );
  });

  it("should leave an included config neutral, since almost every config in a tree is one", () => {
    // Most configs are included ones, so they stay unmarked.
    expect(decorateConfigIcon(mockNodeOf(mockFileOf({ kind: ELtxInventoryRole.INCLUDED })))).toBeNull();
  });

  it("should leave a directory row neutral, which stands for no config at all", () => {
    expect(decorateConfigIcon(mockNodeOf())).toBeNull();
  });

  it("should reserve the severity colours for what is actually a problem", () => {
    // `warning` and `error` belong to the Problems panel, and a role is not a problem.
    const colors: Array<string> = [
      { kind: ELtxInventoryRole.ENTRY_POINT } as const,
      { kind: ELtxInventoryRole.SCHEME_FILE } as const,
      { kind: ELtxInventoryRole.ATTACHMENT } as const,
    ].map((role: LtxInventoryRole) => decorateConfigIcon(mockNodeOf(mockFileOf(role)))?.color ?? "");

    expect(colors.some((color: string) => color.startsWith("warning") || color.startsWith("error"))).toBe(false);
  });
});
