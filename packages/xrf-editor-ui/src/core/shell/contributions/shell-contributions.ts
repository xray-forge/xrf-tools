import { BoundAction, makeObservable, RefObservable } from "@wirestate/mobx";
import { EMPTY_ARRAY } from "@xrf/collections";
import { SHELL_SESSION_TOOL } from "@xrf/ipc/session";
import { Maybe } from "@xrf/types";

import { EToolId } from "@/core/routing/tool";

/**
 * Key of a contribution: the tool it belongs to, or the shell's own key, which the home screen also uses.
 */
export type TShellContributionTool = EToolId | typeof SHELL_SESSION_TOOL;

/**
 * Values one owner contributes for one tool.
 */
interface IShellContribution<T> {
  readonly owner: string;
  readonly tool: TShellContributionTool;
  readonly values: ReadonlyArray<T>;
}

/**
 * Contributions of all owners to one part of the shell, such as its panels, by tool.
 *
 * Owners keep the order in which they first published, and their values are drawn in that order.
 */
export class ShellContributions<T> {
  // Values may hold React elements and render closures, so only replacement is observed.
  @RefObservable()
  private contributions: ReadonlyArray<IShellContribution<T>> = EMPTY_ARRAY;

  /**
   * @param isSame - Returns whether two values draw alike, so repeating them changes nothing; identity by default.
   */
  public constructor(private readonly isSame: (first: T, second: T) => boolean = Object.is) {
    // Composed state is not activated by the container's observable plugin.
    makeObservable(this);
  }

  /**
   * Returns every owner's values for a tool, in the order the owners first published.
   *
   * @param tool - Tool whose values are read.
   */
  public get(tool: TShellContributionTool): ReadonlyArray<T> {
    return this.contributions
      .filter((it: IShellContribution<T>) => it.tool === tool)
      .flatMap((it: IShellContribution<T>) => it.values);
  }

  /**
   * Publishes one owner's values, keeping its first place in the order.
   *
   * Repeating values that draw alike for the same tool changes nothing.
   *
   * @param owner - Id of the publishing registration.
   * @param tool - Tool the values belong to.
   * @param values - Values to publish, copied from the array.
   */
  @BoundAction()
  public publish(owner: string, tool: TShellContributionTool, values: ReadonlyArray<T>): void {
    const index: number = this.contributions.findIndex((it: IShellContribution<T>) => it.owner === owner);
    const previous: Maybe<IShellContribution<T>> = this.contributions[index];

    if (
      previous?.tool === tool &&
      previous.values.length === values.length &&
      previous.values.every((value: T, at: number) => this.isSame(value, values[at]))
    ) {
      return;
    }

    const contribution: IShellContribution<T> = { owner, tool, values: [...values] };

    this.contributions =
      index < 0
        ? [...this.contributions, contribution]
        : this.contributions.map((it: IShellContribution<T>, at: number) => (at === index ? contribution : it));
  }

  /**
   * Removes one owner's values.
   *
   * @param owner - Id of the registration.
   */
  @BoundAction()
  public release(owner: string): void {
    if (this.contributions.some((it: IShellContribution<T>) => it.owner === owner)) {
      this.contributions = this.contributions.filter((it: IShellContribution<T>) => it.owner !== owner);
    }
  }

  /**
   * Removes every owner's values.
   */
  @BoundAction()
  public clear(): void {
    this.contributions = EMPTY_ARRAY;
  }
}
