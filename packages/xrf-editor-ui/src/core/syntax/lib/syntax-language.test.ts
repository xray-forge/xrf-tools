import { describe, expect, it } from "@jest/globals";
import { ESyntaxLanguage } from "@xrf/syntax";

import { getSyntaxLanguage } from "@/core/syntax/lib/syntax-language";

describe("getSyntaxLanguage", () => {
  it("maps the file kinds an archive holds", () => {
    expect(getSyntaxLanguage("configs\\weapons\\wpn_ak74.ltx")).toBe(ESyntaxLanguage.LTX);
    expect(getSyntaxLanguage("scripts\\xr_combat.script")).toBe(ESyntaxLanguage.LUA);
    expect(getSyntaxLanguage("shaders\\r2\\accum_base.ps")).toBe(ESyntaxLanguage.SHADER);
    expect(getSyntaxLanguage("shaders\\r1\\common.h")).toBe(ESyntaxLanguage.SHADER);
    expect(getSyntaxLanguage("configs\\ui\\ui_main.xml")).toBe(ESyntaxLanguage.XML);
  });

  it("reads a shader script as lua, which is what it is", () => {
    // `.s` files live in `shaders/` but are Lua scripts that set up the render pipeline.
    expect(getSyntaxLanguage("shaders\\r1\\blur2.s")).toBe(ESyntaxLanguage.LUA);
    // `.s_` is another spelling of `.s`.
    expect(getSyntaxLanguage("shaders\\r1\\blur2.s_")).toBe(ESyntaxLanguage.LUA);
  });

  it("ignores the case an archive happens to store", () => {
    expect(getSyntaxLanguage("CONFIGS\\SYSTEM.LTX")).toBe(ESyntaxLanguage.LTX);
  });

  it("takes the extension from the file rather than from a directory that has a dot", () => {
    expect(getSyntaxLanguage("configs\\v1.2\\readme")).toBe(ESyntaxLanguage.PLAIN);
    expect(getSyntaxLanguage("configs\\v1.2\\system.ltx")).toBe(ESyntaxLanguage.LTX);
  });

  it("falls back to plain for anything it does not know", () => {
    expect(getSyntaxLanguage("meshes\\actor.ogf")).toBe(ESyntaxLanguage.PLAIN);
    expect(getSyntaxLanguage("readme")).toBe(ESyntaxLanguage.PLAIN);
    expect(getSyntaxLanguage("")).toBe(ESyntaxLanguage.PLAIN);
    // Batch files are left plain on purpose.
    expect(getSyntaxLanguage("shaders\\r1\\c.cmd")).toBe(ESyntaxLanguage.PLAIN);
  });
});
