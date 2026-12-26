/**
 * Address of the source repository this application is built from.
 */
export const REPOSITORY_URL: string = __REPOSITORY_URL__.replace(/^git\+/, "").replace(/(?:\.git)?\/?$/, "");

/**
 * Returns the address of the commit the application was built from.
 */
export function getCommitUrl(commit: string): string {
  return `${REPOSITORY_URL}/commit/${commit}`;
}

/**
 * Returns the address of the workflow run that built the application.
 */
export function getWorkflowRunUrl(runId: string): string {
  return `${REPOSITORY_URL}/actions/runs/${runId}`;
}
