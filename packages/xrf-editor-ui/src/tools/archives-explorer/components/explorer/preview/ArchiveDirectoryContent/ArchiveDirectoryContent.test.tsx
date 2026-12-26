import { describe, expect, it, jest } from "@jest/globals";
import { act, RenderResult, waitFor } from "@testing-library/react";
import { flowResult } from "@wirestate/mobx";
import { EArchivesCommand } from "@xrf/ipc/commands/archives";
import { mockIpcCommands } from "@xrf/ipc/testing";
import { EJobOutcome, JobOutcome } from "@xrf/ipc/types/xrf-job";

import {
  mockArchiveExtractDirectoryResult,
  mockArchiveFileDescriptor,
  mockArchivesVolumes,
} from "@/core/archive/fixtures/archive.mocks";
import { mockSessionResponse } from "@/fixtures/mocks/session.mocks";
import { mockInjectedService } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { ArchivesService } from "@/tools/archives-explorer/services/archives";

import { ArchiveDirectoryContent } from "./ArchiveDirectoryContent";

async function renderExtracted(outcome: JobOutcome): Promise<RenderResult> {
  const destination: string = "C:\\out\\configs";

  mockIpcCommands({
    [EArchivesCommand.RESTORE_SUBJECT]: mockSessionResponse(
      mockArchivesVolumes([mockArchiveFileDescriptor({ name: "configs\\system.ltx" })])
    ),
    [EArchivesCommand.EXTRACT_DIRECTORY]: mockArchiveExtractDirectoryResult({
      outcome,
      destination,
      extractedCount: 1200,
    }),
  });

  const { container, service } = mockInjectedService(ArchivesService);

  const render: RenderResult = renderWithProviders(<ArchiveDirectoryContent path={"configs"} onUnpack={jest.fn()} />, {
    container,
  });

  await waitFor(() => expect(service.subject.isRestored).toBe(true));
  await act(async () => {
    await flowResult(service.extractDirectory({ prefix: "configs", destination, isForced: false }));
  });

  return render;
}

describe("ArchiveDirectoryContent", () => {
  it("reports a finished extraction as extracted", async () => {
    const { getByTestId } = await renderExtracted(EJobOutcome.COMPLETED);

    expect(getByTestId("archive-directory-content")).toHaveTextContent("Extracted 1,200 files to C:\\out\\configs");
  });

  it("says a cancelled extraction stopped, and where its files are", async () => {
    const { getByTestId } = await renderExtracted(EJobOutcome.CANCELLED);

    expect(getByTestId("archive-directory-content")).toHaveTextContent(
      "Stopped after 1,200 files. What was written was left in C:\\out\\configs"
    );
    expect(getByTestId("archive-directory-content")).not.toHaveTextContent("Extracted");
  });
});
