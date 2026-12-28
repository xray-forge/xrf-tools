import { execFileSync } from "node:child_process";

/**
 * Commit the site is built from.
 */
export interface IRevision {
  /** Abbreviated hash. */
  commit: string;
  /** Commit date as `YYYY-MM-DD`. */
  date: string;
}

/**
 * Reads the commit checked out in the repository that holds `directory`.
 *
 * @throws {Error} If git is missing or the directory is in no repository.
 */
export function readRevision(directory: string): IRevision {
  const output: string = execFileSync("git", ["show", "--no-patch", "--format=%h %cs", "HEAD"], {
    cwd: directory,
    encoding: "utf8",
  });

  const [commit, date] = output.trim().split(" ");

  return { commit, date };
}
