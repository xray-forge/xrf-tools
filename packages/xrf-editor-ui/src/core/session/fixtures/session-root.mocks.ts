import { runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";
import { SessionSnapshot } from "@xrf/ipc/types/xrf-session";

import { SessionRootResource } from "@/core/session/lib/session-root-resource";

/**
 * Puts a root on a resource as a restore would, without a read, for a test whose setup cannot wait for one.
 *
 * @param resource - Resource to hold the root, which it owns and releases on close.
 * @param snapshot - Root as the backend holds it.
 * @returns The same snapshot.
 */
export function mockHeldSessionRoot<T>(
  resource: SessionRootResource<T>,
  snapshot: SessionSnapshot<T>
): SessionSnapshot<T> {
  resource["session"].adopt(snapshot);

  runInAction(() => {
    resource["root"] = AsyncState.ready(snapshot);
    resource.isRestored = true;
  });

  return snapshot;
}

/**
 * Clears a resource's root without closing its session, for a test that only needs nothing held.
 */
export function mockLetGoSessionRoot<T>(resource: SessionRootResource<T>): void {
  runInAction(() => {
    resource["root"] = AsyncState.idle();
  });
}
