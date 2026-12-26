import { ExternDescriptor, ExternsProject } from "@xrf/ipc/types/xrf-externs";

import { TCallableExportDescriptor } from "@/tools/exports-explorer/lib/export-descriptors";

/**
 * Creates a callable export.
 *
 * @param overrides - Fields to replace.
 * @returns The export.
 */
export function mockExportDescriptor(overrides: Partial<TCallableExportDescriptor> = {}): TCallableExportDescriptor {
  return {
    kind: "callable",
    name: "play_sound",
    description: null,
    parameters: [{ name: "actor", typing: "game_object", description: null, isOptional: false }],
    returns: { typing: "void", description: null },
    source: { path: "xr_effects.ts", line: 42, column: 2, endLine: 45 },
    ...overrides,
  };
}

/**
 * Creates a list of export declarations.
 *
 * @param overrides - Declarations to append.
 * @returns The default declarations, then the appended ones.
 */
export function mockExportsDeclarations(overrides: Array<ExternDescriptor> = []): Array<ExternDescriptor> {
  return [
    mockExportDescriptor({
      source: { path: "xr_conditions.ts", line: 1, column: 1, endLine: 4 },
      name: "xr_conditions.is_wounded",
    }),
    mockExportDescriptor({ source: { path: "dialogs.ts", line: 1, column: 1, endLine: 4 }, name: "dialogs.is_friend" }),
    mockExportDescriptor({ source: { path: "dialogs.ts", line: 1, column: 1, endLine: 4 }, name: "dialogs.has_item" }),
    mockExportDescriptor({ name: "xr_effects.play_sound" }),
    ...overrides,
  ];
}

/**
 * Creates an exports project.
 *
 * @param overrides - Fields to replace.
 * @returns The project.
 */
export function mockExportsProject(overrides: Partial<ExternsProject> = {}): ExternsProject {
  return {
    root: "C:\\projects\\xrf",
    declarations: mockExportsDeclarations(),
    ...overrides,
  };
}
