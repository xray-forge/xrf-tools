import * as cp from "node:child_process";
import { once } from "node:events";
import * as path from "node:path";
import * as process from "node:process";

/**
 * File in a profile's directory that Cargo keeps locked while it builds the profile.
 */
export const BUILD_LOCK = ".cargo-build-lock";

/**
 * Line a holder prints once it has the lock.
 */
const HELD = "held";
/**
 * Exit code of a holder when another process has the lock, as `lockf` defines it.
 */
const CONFLICT_EXIT_CODE = 75;

/**
 * Creates the command that locks a file as Cargo does (`LockFileEx` on Windows, `flock` elsewhere), which Node cannot
 * do.
 *
 * The command exits with `CONFLICT_EXIT_CODE` when another process has the lock. Otherwise it prints `HELD` and keeps
 * the lock until its input ends, which also happens when this process dies.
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
 * Runs `action` under a profile's build lock, so Cargo waits with any build of the profile.
 *
 * @param {string} profileDirectory - the profile's directory, such as `target/debug`
 * @param {() => void | Promise<void>} action - what to do under the lock
 * @returns {Promise<boolean>} whether the action ran; false when a build holds the lock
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
