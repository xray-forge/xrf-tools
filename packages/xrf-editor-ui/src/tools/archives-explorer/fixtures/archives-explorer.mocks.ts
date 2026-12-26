import { Container } from "@wirestate/core";
import { runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { ArchiveSubject } from "@xrf/ipc/types/xrf-editor-archives";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";
import { EPathEntryKind } from "@xrf/path";
import { Nullable } from "@xrf/types";

import { mockArchivesVolumes } from "@/core/archive/fixtures/archive.mocks";
import { IArchiveEntry } from "@/core/archive/lib/entry";
import { TArchiveContent } from "@/core/archive/lib/selection";
import { mockCommandAnswer } from "@/core/operations/fixtures/command-operation.mocks";
import { mockHeldSessionRoot } from "@/core/session/fixtures/session-root.mocks";
import { mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";
import { mockInjectedService } from "@/fixtures/utils/container";
import { ArchivePreviewService } from "@/tools/archives-explorer/services/archive-preview";
import { ArchivesService } from "@/tools/archives-explorer/services/archives";

/**
 * Services of the archives explorer in one container.
 */
export interface IArchivesExplorerMock {
  container: Container;
  archivesService: ArchivesService;
  previewService: ArchivePreviewService;
}

/**
 * Creates the explorer's services.
 *
 * @param subject - Subject held open, or null for none.
 * @returns Services and their container.
 */
export function mockArchivesExplorer(subject: Nullable<SessionSnapshot<ArchiveSubject>> = null): IArchivesExplorerMock {
  const { container, service: previewService } = mockInjectedService(ArchivePreviewService, [ArchivesService]);
  const archivesService: ArchivesService = container.get(ArchivesService);

  if (subject) {
    mockHeldSessionRoot(archivesService.subject, subject);
  }

  return { archivesService, container, previewService };
}

/**
 * Shows a file as if it was selected and read, for a test that cannot wait for the read.
 *
 * @param explorer - Services of the explorer; an empty volume set is opened when they hold no subject.
 * @param entry - File to show.
 * @param content - Content of the file, or null for a read without content.
 */
export function mockShownArchiveFile(
  explorer: IArchivesExplorerMock,
  entry: IArchiveEntry,
  content: Nullable<TArchiveContent>
): void {
  const { archivesService, previewService } = explorer;
  const sessionId: string = "fixture-session";

  if (archivesService.subject.sessionId === null) {
    mockHeldSessionRoot(archivesService.subject, mockSessionSnapshot(mockArchivesVolumes([]), sessionId));
  }

  mockCommandAnswer(previewService["read"], AsyncState.ready(content));

  runInAction(() => {
    previewService["readFor"] = archivesService.subject.sessionId;
    previewService["view"] = {
      selection: { entry, kind: EPathEntryKind.FILE },
      sessionId: archivesService.subject.sessionId,
    };
  });
}
