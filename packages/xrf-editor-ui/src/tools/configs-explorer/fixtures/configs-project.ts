import { mockInvoke } from "@xrf/ipc/testing";
import { ConfigsProjectDescriptor } from "@xrf/ipc/types/xrf-editor-configs";

import { mockSessionSnapshot } from "@/fixtures/mocks/session.mocks";
import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";

/**
 * Restores an open configs project into a service, as a reload does. Only that restore is answered, so a test's other
 * responses stay in place.
 *
 * @param service - Service to hold the project.
 * @param sessionId - Session id that reads of the project use.
 * @param project - Project fields the test reads.
 * @returns Resolves once the project is held.
 */
export async function mockRestoredConfigsProject(
  service: ConfigsProjectService,
  sessionId: string = "session-1",
  project: Partial<ConfigsProjectDescriptor> = {}
): Promise<void> {
  mockInvoke.mockResolvedValueOnce(mockSessionSnapshot(project as ConfigsProjectDescriptor, sessionId));

  await service.onProvision();
}
