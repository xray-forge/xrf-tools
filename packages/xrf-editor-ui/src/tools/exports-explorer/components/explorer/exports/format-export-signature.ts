import { ExternDescriptor, ExternParameterDescriptor } from "@xrf/ipc/types/xrf-externs";

export function formatExportSignature(declaration: ExternDescriptor): string {
  switch (declaration.kind) {
    case "callable":
      return `${declaration.name}(${declaration.parameters
        .map(
          (parameter: ExternParameterDescriptor) =>
            `${parameter.name}${parameter.isOptional ? "?" : ""}: ${parameter.typing}`
        )
        .join(", ")}): ${declaration.returns.typing}`;

    case "value":
      return `${declaration.name}: ${declaration.typing}`;

    default: {
      return declaration as never;
    }
  }
}
