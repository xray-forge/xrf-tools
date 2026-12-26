// Auto-generated rust bindings. Do not edit it manually.

export type CheckId = string;

/** Immutable report of one check. */
export type CheckReport = {
  /**
   * Milliseconds on the wire, or `null` when the check did not time itself. The key is never omitted, because the IPC
   * bindings cannot type a conditionally skipped field.
   */
  duration: number | null;
  findings: Array<Finding>;
  id: CheckId;
  status: Status;
};

/** Rule violation or checker error, with its severity. */
export type Finding = {
  message: string;
  ruleId: RuleId;
  severity: Severity;
  subject: string | null;
};

/** Immutable report of a command's checks and findings. */
export type Report = {
  checks: Array<CheckReport>;
  status: Status;
};

export type RuleId = string;

/** Severity of a finding, chosen by the producer that knows what the defect costs. */
export enum ESeverity {
  /** Fails its check: the engine asserts on the defect or refuses it, or the file does not read. */
  FAILURE = "failure",
  /** Fails its check only in a strict run: the consumer works around the defect, shows less, or never reaches it. */
  WARNING = "warning",
}

/** Every `ESeverity` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type Severity = `${ESeverity}`;

/** Outcome of a completed check, declared strongest first, the order [`Self::aggregate`] picks by. */
export enum EStatus {
  ERROR = "error",
  FAILED = "failed",
  INCOMPLETE = "incomplete",
  PASSED = "passed",
  SKIPPED = "skipped",
}

/** Every `EStatus` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type Status = `${EStatus}`;
