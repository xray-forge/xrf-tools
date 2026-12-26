import { runInAction } from "@wirestate/mobx";
import { AsyncState } from "@xrf/async";

import { CommandOperation } from "@/core/operations/lib/command-operation";

/**
 * Sets an operation's answer directly, for a test whose setup cannot wait for a run.
 */
export function mockCommandAnswer<T>(operation: CommandOperation<T>, answer: AsyncState<T>): void {
  runInAction(() => {
    operation["answer"] = answer;
  });
}
