// Auto-generated rust bindings. Do not edit it manually.

/** Every `kind` the `ExternContractDescriptor` union is told apart by, so a switch or a comparison names one. */
export enum EExternContractDescriptor {
  CALLABLE = "callable",
  VALUE = "value",
}

/** Contract of an extern: callable or value. */
export type ExternContractDescriptor =
  | { kind: "callable"; parameters: Array<ExternParameterDescriptor>; returns: ExternReturnDescriptor }
  | { kind: "value"; typing: string };

/** Extern declaration as the editor shows it. */
export type ExternDescriptor = {
  name: string;
  description: string | null;
  source: ExternSourceDescriptor;
} & ExternContractDescriptor;

/** Parameter of a callable extern, as the editor shows it. */
export type ExternParameterDescriptor = {
  name: string;
  typing: string;
  description: string | null;
  isOptional: boolean;
};

/** Return contract of a callable extern. */
export type ExternReturnDescriptor = {
  typing: string;
  description: string | null;
};

/** Source text that declares an extern. */
export type ExternSourceContent = {
  name: string;
  path: string;
  line: number;
  endLine: number;
  content: string;
};

/** Source location of an extern declaration, relative to the declarations root. */
export type ExternSourceDescriptor = {
  path: string;
  line: number;
  column: number;
  /** Last line of the declaration, inclusive. */
  endLine: number;
};

/** Parsed externs with the root they came from. */
export type ExternsProject = {
  root: string;
  declarations: Array<ExternDescriptor>;
};
