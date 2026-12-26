import { ExternDescriptor } from "@xrf/ipc/types/xrf-externs";

/**
 * Callable variant of the generated extern descriptor.
 */
export type TCallableExportDescriptor = Extract<ExternDescriptor, { kind: "callable" }>;
