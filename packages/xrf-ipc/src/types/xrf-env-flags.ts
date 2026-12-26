// Auto-generated rust bindings. Do not edit it manually.

/** Kind of a variable: who sets it and when it is read. */
export enum EEnvFlagKind {
  /** Read by a running binary, set by whoever starts it. */
  RUNTIME = "runtime",
  /** Read by a third-party library; the application only reports it. */
  PASS_THROUGH = "passThrough",
  /** Read while the workspace builds, by a build script, `cargo make` or CI. */
  BUILD = "build",
}

/** Every `EEnvFlagKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type EnvFlagKind = `${EEnvFlagKind}`;

/** State of a variable in a running binary. */
export type EnvFlagReading = {
  name: string;
  kind: EnvFlagKind;
  /** Effect of the variable, in one sentence. */
  description: string;
  /** Default, applied when the variable is unset or invalid. */
  default: string;
  /** Value as set; `None` when unset or blank. */
  value: string | null;
  /** Value in use, in the table's spelling; `None` when unset or invalid, so the default applies. */
  applied: string | null;
};
