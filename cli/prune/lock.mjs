import * as cp from "node:child_process";
import { once } from "node:events";
import * as path from "node:path";
import * as process from "node:process";

/** The file in a profile's directory that Cargo holds locked for as long as a build of the profile runs. */
export const BUILD_LOCK = ".cargo-build-lock";

/** What a holder prints once the lock is its own. */
const HELD = "held";
/** What a holder exits with where another holds the lock: `lockf`'s own code for it. */
const CONFLICT_EXIT_CODE = 75;

/**
 * The command that takes a file's lock the way Cargo does (`LockFileEx` on Windows, `flock` elsewhere), which Node
 * cannot: it exits with `CONFLICT_EXIT_CODE` where another holds the lock, and otherwise prints `HELD` and keeps it
 * until its input ends, as it does when this process dies.
 *
 * @param {string} file - the file to lock
 * @returns {[string, Array<string>]} the command and its arguments
 */
function createHolder(file) {
  const hold = ["/bin/sh", "-c", `echo ${HELD}; cat`];

  switch (process.platform) {
    case "win32":
      return [
        "powershell.exe",
        [
          "-NoProfile",
          "-NonInteractive",
          "-Command",
          "$ErrorActionPreference = 'Stop';" +
            `$file = [IO.File]::Open('${file.replaceAll("'", "''")}', 'Open', 'ReadWrite', 'ReadWrite,Delete');` +
            `try { $file.Lock(0, [long]::MaxValue) } catch [IO.IOException] { exit ${CONFLICT_EXIT_CODE} };` +
            `'${HELD}'; [void][Console]::In.ReadToEnd()`,
        ],
      ];
    case "darwin":
      return ["/usr/bin/lockf", ["-s", "-k", "-t", "0", file, ...hold]];
    default:
      return ["flock", ["--nonblock", "--conflict-exit-code", String(CONFLICT_EXIT_CODE), file, ...hold]];
  }
}

/**
 * Runs `action` while no build of a profile can start: Cargo waits until it is over.
 *
 * @param {string} profileDirectory - the profile's directory, such as `target/debug`
 * @param {() => void | Promise<void>} action - what to do under the lock
 * @returns {Promise<boolean>} whether it ran, which it does not while a build does
 */
export async function runUnderBuildLock(profileDirectory, action) {
  const file = path.join(profileDirectory, BUILD_LOCK);
  const holder = cp.spawn(...createHolder(file), { stdio: ["pipe", "pipe", "inherit"] });
  const closed = once(holder, "close");
  const exitCode = await Promise.race([once(holder.stdout, "data").then(() => null), closed.then(([code]) => code)]);

  if (exitCode === CONFLICT_EXIT_CODE) {
    return false;
  }

  if (exitCode !== null) {
    throw new Error(`'${file}' is not locked: ${holder.spawnfile} exited with ${exitCode}`);
  }

  try {
    await action();
  } finally {
    holder.stdin.end();
    await closed;
  }

  return true;
}
