import { describe, expect, it } from "@jest/globals";
import { RenderResult, waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { EConfigsCommand } from "@xrf/ipc/commands/configs";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { ConfigsDocument } from "@xrf/ipc/types/xrf-editor-configs";
import {
  LtxSchemaFieldDeclaration,
  LtxSchemaFieldReport,
  LtxSectionSchemaReport,
} from "@xrf/ipc/types/xrf-ltx-inspect";

import { mockSessionRead } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { ConfigsSchemaPanel } from "@/tools/configs-explorer/components/panels/ConfigsSchemaPanel/ConfigsSchemaPanel";
import { mockRestoredConfigsProject } from "@/tools/configs-explorer/fixtures/configs-project";
import { ConfigsDocumentService } from "@/tools/configs-explorer/services/configs-document";
import { ConfigsFindingsService } from "@/tools/configs-explorer/services/configs-findings";
import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";
import { ConfigsResolvedService } from "@/tools/configs-explorer/services/configs-resolved";
import { ConfigsSchemaService } from "@/tools/configs-explorer/services/configs-schema";

const ENTRY: string = "configs\\system.ltx";

function declaredOf(dataType: string, declaration: Partial<LtxSchemaFieldDeclaration> = {}): LtxSchemaFieldDeclaration {
  return {
    dataType,
    default: null,
    description: "",
    enumDescriptions: [],
    isByPattern: false,
    isOptional: false,
    ...declaration,
  };
}

function fieldOf(
  name: string,
  declared: LtxSchemaFieldReport["declared"],
  value: string | null,
  issues: Array<string> = []
): LtxSchemaFieldReport {
  return {
    declared,
    issues,
    name,
    resolved: value === null ? null : { key: name, origin: { file: null, kind: "declared" }, value },
  };
}

async function renderSchema(report: LtxSectionSchemaReport): Promise<RenderResult> {
  const container: Container = mockContainer([
    ConfigsProjectService,
    ConfigsDocumentService,
    ConfigsSchemaService,
    ConfigsFindingsService,
    ConfigsResolvedService,
  ]);
  const documentService: ConfigsDocumentService = container.get(ConfigsDocumentService);

  await mockRestoredConfigsProject(container.get(ConfigsProjectService));
  documentService.document = documentService.document.asReady({
    findings: [],
    structure: { entryPoints: [ENTRY], includes: [], parseError: null, path: ENTRY, rootEntries: [], sections: [] },
    text: { isNormalized: true, lines: [], path: ENTRY },
  } as ConfigsDocument);
  documentService.selectSection(report.section);

  mockIpcCommands({ [EConfigsCommand.READ_SECTION_SCHEMA]: mockSessionRead(report) });

  return renderWithProviders(<ConfigsSchemaPanel />, { container });
}

describe("ConfigsSchemaPanel", () => {
  it("names the schema, where it is named, and what each field is asked for", async () => {
    const { getByText } = await renderSchema({
      entry: ENTRY,
      fields: [
        fieldOf("cost", declaredOf("u32"), "4000"),
        fieldOf("description", declaredOf("string", { isOptional: true }), null),
        fieldOf("bone_1", declaredOf("f32", { isByPattern: true, isOptional: true }), "0.5"),
      ],
      issues: [],
      schema: {
        description: "",
        name: "$weapon",
        origin: { file: ENTRY, kind: "inherited", section: "wpn_base" },
        state: "declared",
      },
      section: "wpn_child",
    });

    await waitFor(() => expect(getByText("$weapon")).toBeInTheDocument());

    // The text of `[wpn_child]:wpn_base` does not say this.
    expect(getByText(`$schema inherited from [wpn_base] in ${ENTRY}`)).toBeInTheDocument();
    expect(getByText("u32")).toBeInTheDocument();
    expect(getByText("4000")).toBeInTheDocument();
    expect(getByText("string (optional)")).toBeInTheDocument();
    expect(getByText("not supplied")).toBeInTheDocument();
    expect(getByText("f32 (by pattern)")).toBeInTheDocument();
  });

  it("shows what the schema says for a person", async () => {
    const { getByText } = await renderSchema({
      entry: ENTRY,
      fields: [
        fieldOf(
          "scope_status",
          declaredOf("0, 1", {
            description: "How the scope is mounted.",
            enumDescriptions: [
              { description: "takes no scope", word: "0" },
              { description: "part of the weapon", word: "1" },
            ],
          }),
          "1"
        ),
        fieldOf("allow_ricochet", declaredOf("bool", { default: "true", isOptional: true }), null),
      ],
      issues: [],
      schema: { description: "A weapon in hands.", name: "$weapon", origin: null, state: "declared" },
      section: "wpn",
    });

    await waitFor(() => expect(getByText("A weapon in hands.")).toBeInTheDocument());

    expect(getByText("How the scope is mounted.")).toBeInTheDocument();
    expect(getByText(/takes no scope$/)).toHaveTextContent("0: takes no scope");
    expect(getByText(/part of the weapon$/)).toHaveTextContent("1: part of the weapon");
    expect(getByText("not supplied, true by default")).toBeInTheDocument();
  });

  it("draws plain rows for a section that takes no schema", async () => {
    const { getByText } = await renderSchema({
      entry: ENTRY,
      fields: [fieldOf("cost", null, "100")],
      issues: [],
      schema: null,
      section: "wpn_plain",
    });

    await waitFor(() => expect(getByText("no schema")).toBeInTheDocument());

    expect(getByText("100")).toBeInTheDocument();
  });

  it("says that the section's name gave the schema", async () => {
    const { getByText } = await renderSchema({
      entry: ENTRY,
      fields: [],
      issues: [],
      schema: { description: "", name: "$wounded", origin: null, state: "declared" },
      section: "wounded@guard",
    });

    await waitFor(() => expect(getByText("taken by the section's name")).toBeInTheDocument());
  });

  it("says that a schema may be in a file that does not read", async () => {
    const { getByText } = await renderSchema({
      entry: ENTRY,
      fields: [],
      issues: [],
      schema: { description: "", name: "$weapon", origin: { file: ENTRY, kind: "declared" }, state: "unknown" },
      section: "wpn",
    });

    await waitFor(() => expect(getByText(/^Not checked: a schema file does not read/)).toBeInTheDocument());
  });

  it("shows the problems of the section and of each field", async () => {
    const { getByText, queryByText } = await renderSchema({
      entry: ENTRY,
      fields: [
        fieldOf("cost", declaredOf("u32"), null, ["is missing"]),
        fieldOf("extra", null, "1", ["is not in the schema"]),
      ],
      issues: ["names the schema '$weapom', which no file declares"],
      schema: { description: "", name: "$weapom", origin: { file: ENTRY, kind: "declared" }, state: "undeclared" },
      section: "wpn_broken",
    });

    await waitFor(() => expect(getByText("is missing")).toBeInTheDocument());

    expect(getByText("is not in the schema")).toBeInTheDocument();
    expect(getByText("names the schema '$weapom', which no file declares")).toBeInTheDocument();
    // The problem says it already.
    expect(queryByText("not supplied")).not.toBeInTheDocument();
  });
});
