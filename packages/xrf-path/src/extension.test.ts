import { describe, expect, it } from "@jest/globals";

import { getFileExtension, getFoldedFileExtension } from "#/extension";

describe("getFileExtension", () => {
  it("reads whatever follows the last dot of the last segment", () => {
    expect(getFileExtension("configs\\system.ltx")).toBe("ltx");
    expect(getFileExtension("configs/system.ltx")).toBe("ltx");
    expect(getFileExtension("system.ltx")).toBe("ltx");
  });

  it("answers with the spelling as authored, because a name table records one that way", () => {
    // The Rust splitter this mirrors does not fold case either.
    expect(getFileExtension("TEXTURES\\A.DDS")).toBe("DDS");
    expect(getFoldedFileExtension("TEXTURES\\A.DDS")).toBe("dds");
  });

  it("treats a leading dot as an extension, because the engine ships one", () => {
    // `shaders\r1\.s` is a Lua script the engine loads, not a hidden file.
    expect(getFileExtension("shaders\\r1\\.s")).toBe("s");
    expect(getFileExtension(".s")).toBe("s");
  });

  it("does not read a dot in a directory name as an extensionless file's extension", () => {
    expect(getFileExtension("configs\\weapons.old\\readme")).toBe("");
    expect(getFileExtension("gamedata\\spawns")).toBe("");
  });
});
