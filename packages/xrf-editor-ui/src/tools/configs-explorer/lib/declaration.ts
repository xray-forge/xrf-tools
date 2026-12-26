import { ELtxDeclarationStatement, LtxDeclaration } from "@xrf/ipc/types/xrf-ltx-inspect";

/**
 * Formats a found statement as the file writes it: the section header, then the field line, each with its prefix.
 *
 * @param declaration - Statement to format.
 * @returns Text of the statement.
 */
export function describeDeclaration(declaration: LtxDeclaration): string {
  const header: string = declaration.section === null ? "" : `${declaration.sectionOperation}[${declaration.section}]`;

  if (declaration.kind === ELtxDeclarationStatement.SECTION) {
    return declaration.parents.length ? `${header}:${declaration.parents.join(", ")}` : header;
  }

  const field: string =
    declaration.value === null
      ? `${declaration.operation}${declaration.name}`
      : `${declaration.operation}${declaration.name} = ${declaration.value}`;

  // A key before the first header has no section, so only its line is shown.
  return header ? `${header} ${field}` : field;
}
