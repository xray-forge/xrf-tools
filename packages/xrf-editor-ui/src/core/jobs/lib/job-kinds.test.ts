import { readdirSync } from "node:fs";
import { dirname, resolve } from "node:path";

import { describe, expect, it, jest } from "@jest/globals";
import { ARCHIVES_JOB_PACK } from "@xrf/ipc/types/xrf-editor-archives";
import {
  TEXTURES_JOB_COMPARE_ENCODINGS,
  TEXTURES_JOB_MAKE_BUMP,
  TEXTURES_JOB_SAVE,
  TEXTURES_JOB_SAVE_AS,
} from "@xrf/ipc/types/xrf-editor-textures";

import { EToolId } from "@/core/routing/tool";

import { findJobKind, JOB_KINDS } from "./job-kinds";

const TYPES_DIRECTORY: string = dirname(require.resolve("@xrf/ipc/types/xrf-editor-core"));

/**
 * Every `<DOMAIN>_JOB_<OPERATION>` constant of the generated editor modules, so a new crate's kinds are covered too.
 */
const DECLARED_KINDS: Array<string> = readdirSync(TYPES_DIRECTORY)
  .filter((file) => file.startsWith("xrf-editor-") && file.endsWith(".ts"))
  .flatMap((file) => Object.entries(jest.requireActual<Record<string, unknown>>(resolve(TYPES_DIRECTORY, file))))
  .filter(([name, value]) => /^[A-Z][A-Z_]*_JOB_[A-Z_]+$/.test(name) && typeof value === "string")
  .map(([, value]) => value as string);

describe("JOB_KINDS", () => {
  it("reads the generated job kinds", () => {
    expect(DECLARED_KINDS).toContain(ARCHIVES_JOB_PACK);
  });

  it("describes every job kind the backend declares, under its own kind", () => {
    for (const kind of DECLARED_KINDS) {
      expect(findJobKind(kind)?.kind).toBe(kind);
    }
  });

  it("describes no kind the backend does not declare", () => {
    expect(Object.keys(JOB_KINDS).sort()).toEqual([...DECLARED_KINDS].sort());
  });

  it("credits the textures editor for the jobs it starts", () => {
    for (const kind of [
      TEXTURES_JOB_SAVE,
      TEXTURES_JOB_SAVE_AS,
      TEXTURES_JOB_MAKE_BUMP,
      TEXTURES_JOB_COMPARE_ENCODINGS,
    ]) {
      expect(findJobKind(kind)?.source).toBe(EToolId.TEXTURES_EDITOR);
    }
  });
});
