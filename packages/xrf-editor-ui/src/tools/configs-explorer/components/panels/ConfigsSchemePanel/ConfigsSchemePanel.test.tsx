import { describe, expect, it } from "@jest/globals";
import { RenderResult, waitFor } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { EConfigsCommand } from "@xrf/ipc/commands/configs";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { ConfigsDocument } from "@xrf/ipc/types/xrf-editor-configs";
import { LtxSchemeFieldReport, LtxSectionSchemeReport } from "@xrf/ipc/types/xrf-ltx-inspect";

import { mockSessionRead } from "@/fixtures/mocks/session.mocks";
import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { ConfigsSchemePanel } from "@/tools/configs-explorer/components/panels/ConfigsSchemePanel/ConfigsSchemePanel";
import { mockRestoredConfigsProject } from "@/tools/configs-explorer/fixtures/configs-project";
import { ConfigsDocumentService } from "@/tools/configs-explorer/services/configs-document";
import { ConfigsFindingsService } from "@/tools/configs-explorer/services/configs-findings";
import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";
import { ConfigsResolvedService } from "@/tools/configs-explorer/services/configs-resolved";
import { ConfigsSchemeService } from "@/tools/configs-explorer/services/configs-scheme";

const ENTRY: string = "configs\\system.ltx";

function fieldOf(name: string, declared: LtxSchemeFieldReport["declared"], value: string | null): LtxSchemeFieldReport {
  return {
    declared,
    name,
    resolved: value === null ? null : { key: name, origin: { file: null, kind: "declared" }, value },
  };
}

async function renderScheme(report: LtxSectionSchemeReport): Promise<RenderResult> {
  const container: Container = mockContainer([
    ConfigsProjectService,
    ConfigsDocumentService,
    ConfigsSchemeService,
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

  mockIpcCommands({ [EConfigsCommand.READ_SECTION_SCHEME]: mockSessionRead(report) });

  return renderWithProviders(<ConfigsSchemePanel />, { container });
}

describe("ConfigsSchemePanel", () => {
  it("names the rule, where the binding is written, and what each field is asked for", async () => {
    const { getByText } = await renderScheme({
      entry: ENTRY,
      fields: [
        fieldOf("cost", { dataType: "u32", isAny: false, isArray: false, isOptional: false }, "4000"),
        fieldOf("description", { dataType: "string", isAny: false, isArray: false, isOptional: true }, null),
      ],
      inheritedFrom: "wpn_base",
      isDeclared: true,
      isStrict: true,
      scheme: "$weapon",
      section: "wpn_child",
    });

    await waitFor(() => expect(getByText("$weapon")).toBeInTheDocument());

    // The text of `[wpn_child]:wpn_base` does not say this.
    expect(getByText("inherited from wpn_base")).toBeInTheDocument();
    expect(getByText("strict")).toBeInTheDocument();
    expect(getByText("u32")).toBeInTheDocument();
    expect(getByText("4000")).toBeInTheDocument();
    // Declared, optional and missing, which is no finding even under a strict scheme.
    expect(getByText("string?")).toBeInTheDocument();
    expect(getByText("not supplied")).toBeInTheDocument();
  });

  it("draws plain rows for a section no scheme judges", async () => {
    // Most of a game tree binds no scheme, so no field is marked as undeclared.
    const { getByText, queryByText } = await renderScheme({
      entry: ENTRY,
      fields: [fieldOf("cost", null, "100")],
      inheritedFrom: null,
      isDeclared: false,
      isStrict: false,
      scheme: null,
      section: "wpn_plain",
    });

    await waitFor(() => expect(getByText("no scheme")).toBeInTheDocument());

    expect(getByText("100")).toBeInTheDocument();
    expect(queryByText("undeclared")).not.toBeInTheDocument();
  });

  it("marks a missing required field of a scheme that is not strict", async () => {
    const { getByText } = await renderScheme({
      entry: ENTRY,
      fields: [fieldOf("cost", { dataType: "u32", isAny: false, isArray: false, isOptional: false }, null)],
      inheritedFrom: null,
      isDeclared: true,
      isStrict: false,
      scheme: "$weapon",
      section: "wpn_broken",
    });

    await waitFor(() => expect(getByText("required, and not supplied")).toBeInTheDocument());
  });

  it("marks a field the scheme never named, once a scheme is judging the section", async () => {
    const { getByText } = await renderScheme({
      entry: ENTRY,
      fields: [fieldOf("unexpected_field", null, "1")],
      inheritedFrom: null,
      isDeclared: true,
      isStrict: true,
      scheme: "$weapon",
      section: "wpn_broken",
    });

    await waitFor(() => expect(getByText("undeclared")).toBeInTheDocument());
  });
});
