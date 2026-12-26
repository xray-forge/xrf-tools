import { useInjection } from "@wirestate/react";
import { EMPTY_ARRAY } from "@xrf/collections";
import { JobDescription } from "@xrf/ipc/types/xrf-editor-core";

import { JobsService } from "@/core/jobs/services/jobs.service";
import { usePolledCommand } from "@/core/operations/lib/use-polled-command";

/**
 * Lists the jobs the backend is running and the last few it finished, sharing one poll between readers.
 *
 * @returns The latest listing, empty until the first answer arrives.
 */
export function useJobsListing(): ReadonlyArray<JobDescription> {
  const jobsService: JobsService = useInjection(JobsService);

  return usePolledCommand(jobsService.listing) ?? EMPTY_ARRAY;
}
