// Auto-generated rust bindings. Do not edit it manually.

/** Every `kind` the `ExternContractDescriptor` union is told apart by, so a switch or a comparison names one. */
export enum EExternContractDescriptor {
  CALLABLE = "callable",
  VALUE = "value",
}

/** The mutually exclusive contracts an extern can expose. */
export type ExternContractDescriptor =
  | { kind: "callable"; parameters: Array<ExternParameterDescriptor>; returns: ExternReturnDescriptor }
  | { kind: "value"; typing: string };

/** One extern declaration projected for the application-facing externs project. */
export type ExternDescriptor = {
  name: string;
  description: string | null;
  source: ExternSourceDescriptor;
} & ExternContractDescriptor;

/** One callable parameter projected for the application-facing externs project. */
export type ExternParameterDescriptor = {
  name: string;
  typing: string;
  description: string | null;
  isOptional: boolean;
};

/** The return contract of a callable extern. */
export type ExternReturnDescriptor = {
  typing: string;
  description: string | null;
};

/** The source text that declares one extern. */
export type ExternSourceContent = {
  name: string;
  path: string;
  line: number;
  endLine: number;
  content: string;
};

/** Project-relative source location of an extern declaration. */
export type ExternSourceDescriptor = {
  path: string;
  line: number;
  column: number;
  /** Last line of the declaration, inclusive, so its body can be fetched without parsing again. */
  endLine: number;
};

/** Parsed externs and the project they came from. */
export type ExternsProject = {
  root: string;
  declarations: Array<ExternDescriptor>;
};
