import { describe, expect, it } from "@jest/globals";
import { Logger } from "@xrf/logging";

describe("module name token", () => {
  it("resolves to this file's own name", () => {
    // A missed replacement throws when the module loads and never reaches this line.
    expect(__MODULE_NAME__).toBe("vite.test");
  });

  it("is what a logger built here tags its output with", () => {
    expect(new Logger(__MODULE_NAME__).prefix).toBe("vite.test");
  });

  it("survives as a plain string, not an identifier the bundler can rename", () => {
    expect(typeof __MODULE_NAME__).toBe("string");
  });
});
