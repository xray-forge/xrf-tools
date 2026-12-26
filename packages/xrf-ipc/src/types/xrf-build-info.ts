// Auto-generated rust bindings. Do not edit it manually.

/** Provenance of a binary, recorded when it was compiled. */
export type BuildInfo = {
  /** Crate version of the binary. */
  version: string;
  /** Kind of the build, such as a development or an optimized one. */
  kind: BuildKind;
  /** Full hash of the source commit. */
  commit: string | null;
  /** Branch or tag of the build. */
  reference: string | null;
  /** Whether the binary's sources had uncommitted changes or untracked files; also true when Git could not tell. */
  isDirty: boolean;
  /** Time the build script ran, in RFC 3339. */
  builtAt: string | null;
  /** Target triple of the binary. */
  target: string | null;
  /** Version line of the compiler. */
  rustc: string | null;
  /** Cargo profile name. */
  profile: string | null;
  /**
   * Optimization level, with the link-time optimization and codegen units that the environment overrode, or
   * `profile default` for each it did not.
   */
  optimization: string | null;
  /** Identifier of the CI run; `None` for a local build. */
  runId: string | null;
};

/** Kind of a build. */
export enum EBuildKind {
  /** Built on a developer machine. */
  LOCAL = "local",
  /** CI build made for fast turnaround rather than size. */
  DEVELOPMENT = "development",
  /** Release build with the full optimization of the release profile. */
  OPTIMIZED = "optimized",
}

/** Every `EBuildKind` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type BuildKind = `${EBuildKind}`;
