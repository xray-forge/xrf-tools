import { describe, expect, it, jest } from "@jest/globals";
import { reaction } from "@wirestate/mobx";
import { call, TFlow } from "@xrf/flow";
import { Logger } from "@xrf/logging";
import { Nullable } from "@xrf/types";

import { EditedDocument, IEditedPart, IEditGesture } from "@/core/editing";
import { IMockEditedDocument, IMockSource, mockEditedDocument } from "@/core/editing/fixtures/edited-document.mocks";
import { deferred, IDeferred } from "@/fixtures/utils/promise";

import { STEP_LIMIT } from "./edit-history";

interface IMockSaved extends IMockEditedDocument {
  answer: IDeferred<Nullable<IMockSource>>;
}

function mockSavedDocument(): IMockSaved {
  const answer: IDeferred<Nullable<IMockSource>> = deferred();

  return {
    ...mockEditedDocument({
      *write(): TFlow<Nullable<IMockSource>> {
        return yield* call(answer.promise);
      },
    }),
    answer,
  };
}

function mockWrittenDocument(): IMockEditedDocument {
  const mocked: IMockEditedDocument = mockEditedDocument({
    // eslint-disable-next-line require-yield
    *write(source: IMockSource): TFlow<Nullable<IMockSource>> {
      return { ...source, ...mocked.part.changes };
    },
  });

  return mocked;
}

function set({ document, part }: IMockEditedDocument, values: Partial<IMockSource>): void {
  document.edit("Set", () => part.change(values));
}

function setApart(mocked: IMockEditedDocument, values: Partial<IMockSource>): void {
  mocked.document.history.seal();
  set(mocked, values);
}

function getValues({ part }: IMockEditedDocument): IMockSource {
  return { x: part.get("x"), y: part.get("y"), name: part.get("name") };
}

function countSteps({ document }: IMockEditedDocument): number {
  let count: number = 0;

  while (document.history.undoLabel !== null) {
    document.history.undo();
    count += 1;
  }

  return count;
}

describe("EditedDocument", () => {
  it("undoes everything and redoes everything, and is as it was at each end", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();
    const { document } = mocked;

    setApart(mocked, { x: 1 });
    setApart(mocked, { name: "first", y: 2 });
    setApart(mocked, { name: null });
    document.discard();
    setApart(mocked, { x: 7 });

    expect(countSteps(mocked)).toBe(5);
    expect(getValues(mocked)).toEqual({ x: 0, y: 0, name: undefined });
    expect(document.unsavedCount).toBe(0);

    while (document.history.redoLabel !== null) {
      document.history.redo();
    }

    expect(getValues(mocked)).toEqual({ x: 7, y: 0, name: undefined });
    expect(document.unsavedCount).toBe(1);
  });

  it("makes no step of an edit that changes nothing, and keeps what can be redone", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    set(mocked, { x: 1 });
    mocked.document.history.undo();
    set(mocked, { x: 0 });

    expect(mocked.document.history.undoLabel).toBeNull();
    expect(mocked.document.history.redoLabel).toBe("Set");
  });

  it("holds a value put back by hand as saved", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    setApart(mocked, { x: 1 });
    setApart(mocked, { x: 0 });

    expect(mocked.document.unsavedCount).toBe(0);
    expect(mocked.part.isEdited("x")).toBe(false);
  });

  it("drops what was undone once something else is done", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    set(mocked, { x: 1 });
    mocked.document.history.undo();
    set(mocked, { y: 1 });

    expect(mocked.document.history.redoLabel).toBeNull();
  });

  it("tells an absent value from one that was cleared", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    set(mocked, { name: null });

    expect(mocked.part.changes).toEqual({ name: null });

    mocked.document.history.undo();

    expect(mocked.part.get("name")).toBeUndefined();
    expect(mocked.document.unsavedCount).toBe(0);
  });

  it("stays right about what is unsaved past the cap on steps", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    for (let x: number = 1; x <= STEP_LIMIT + 2; x += 1) {
      setApart(mocked, { x });
    }

    expect(countSteps(mocked)).toBe(STEP_LIMIT);
    expect(mocked.part.get("x")).toBe(2);
    expect(mocked.document.unsavedCount).toBe(1);
  });

  it("covers every part in one step, and tells each its keys once with all values in place", () => {
    interface ILabels {
      title: string;
    }

    const seen: Array<unknown> = [];
    const document: EditedDocument<IMockSource> = new EditedDocument(new Logger("test"));
    const numbers: IEditedPart<IMockSource> = document.part<IMockSource>({ read: (source, key) => source[key] });
    const labels: IEditedPart<ILabels> = document.part<ILabels>({ read: () => "" });

    numbers.onReveal((keys) => seen.push([keys, numbers.get("x"), labels.get("title")]));
    labels.onReveal((keys) => seen.push([keys, numbers.get("x"), labels.get("title")]));

    document.open({ x: 0, y: 0 });
    document.edit("Both", () => {
      numbers.change({ x: 1, y: 0 });
      labels.change({ title: "one" });
    });
    document.history.undo();
    document.history.redo();

    expect(seen).toEqual([
      [["x"], 0, ""],
      [["title"], 0, ""],
      [["x"], 1, "one"],
      [["title"], 1, "one"],
    ]);
  });

  it("tells a view that stopped following nothing more", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();
    const seen: Array<ReadonlyArray<string>> = [];
    const stop: () => void = mocked.part.onReveal((keys) => seen.push(keys));

    set(mocked, { x: 1 });
    mocked.document.history.undo();
    stop();
    mocked.document.history.redo();

    expect(seen).toEqual([["x"]]);
  });

  it("wakes only what reads a changed key", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();
    const onChange = jest.fn();
    const dispose = reaction(() => mocked.part.get("y"), onChange);

    set(mocked, { x: 1 });

    expect(onChange).not.toHaveBeenCalled();

    set(mocked, { y: 1 });

    expect(onChange).toHaveBeenCalledTimes(1);

    dispose();
  });

  it("ignores edits and gestures once it is closed, as a control's last value sent while leaving", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();
    const gesture: IEditGesture = mocked.document.begin("Drag");
    const change = jest.fn();

    mocked.document.close();
    gesture.change(change);
    mocked.document.edit("Late", change);
    mocked.document.begin("Late").change(change);

    expect(change).not.toHaveBeenCalled();
    expect(mocked.document.history.undoLabel).toBeNull();
  });
});

describe("EditedDocument misuse", () => {
  it("refuses a change outside an edit", () => {
    const { document, part } = mockEditedDocument();

    expect(() => part.change({ x: 1 })).toThrow(/outside an edit/);
    expect(part.get("x")).toBe(0);
    expect(document.unsavedCount).toBe(0);
  });

  it.each<[string, (mocked: IMockEditedDocument) => unknown, RegExp]>([
    ["throws", (): unknown => JSON.parse("{"), /JSON/],
    ["waits", async (): Promise<void> => undefined, /cannot wait/],
    ["holds another edit", (mocked) => set(mocked, { y: 2 }), /still being made/],
    ["opens a gesture", ({ document }) => void document.begin("Inner"), /still being made/],
    ["undoes", ({ document }) => document.history.undo(), /still being made/],
  ])("puts everything back where an edit or a gesture %s", (_, misuse, message) => {
    const mocked: IMockEditedDocument = mockEditedDocument();
    const { document, part } = mocked;

    function change(): unknown {
      part.change({ x: 2, y: 2 });

      return misuse(mocked);
    }

    setApart(mocked, { x: 1 });

    expect(() => document.edit("Wrong", change)).toThrow(message);
    expect(getValues(mocked)).toEqual({ x: 1, y: 0, name: undefined });

    const gesture: IEditGesture = document.begin("Drag");

    gesture.change(() => part.change({ y: 5 }));

    expect(() => gesture.change(change)).toThrow(message);
    expect(getValues(mocked)).toEqual({ x: 1, y: 5, name: undefined });

    gesture.cancel();

    expect(countSteps(mocked)).toBe(1);
  });
});

describe("EditedDocument steps", () => {
  it("joins the values of one control into a step until sealed", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    set(mocked, { x: 1, y: 0 });
    set(mocked, { x: 2, y: 1 });
    setApart(mocked, { x: 3, y: 1 });
    mocked.document.history.undo();

    expect(getValues(mocked)).toMatchObject({ x: 2, y: 1 });

    mocked.document.history.undo();

    expect(getValues(mocked)).toMatchObject({ x: 0, y: 0 });
  });

  it("starts a step at other keys", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    set(mocked, { x: 1 });
    set(mocked, { y: 1 });
    set(mocked, { x: 2 });

    expect(countSteps(mocked)).toBe(3);
  });

  it("drops a joined step that came back to its start, and joins nothing to the one before it", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    set(mocked, { x: 1 });
    setApart(mocked, { x: 2 });
    set(mocked, { x: 1 });
    set(mocked, { x: 3 });
    mocked.document.history.undo();

    expect(mocked.part.get("x")).toBe(1);
    expect(countSteps(mocked)).toBe(1);
  });

  it("makes a step of its own joined with no edit before or after it, even to the same keys", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    set(mocked, { x: 1 });
    mocked.document.step("Choose", () => mocked.part.change({ x: 2 }));
    set(mocked, { x: 3 });

    expect(countSteps(mocked)).toBe(3);
  });

  it("discards as a step of its own, which can be undone", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    set(mocked, { x: 1 });
    mocked.document.discard();

    expect(mocked.document.unsavedCount).toBe(0);

    mocked.document.history.undo();

    expect(mocked.part.get("x")).toBe(1);
  });
});

describe("EditedDocument gestures", () => {
  it("makes one step of everything between its start and its commit, whatever seals meanwhile", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();
    const { document, part } = mocked;
    const gesture: IEditGesture = document.begin("Drag");

    expect(document.history.undoLabel).toBeNull();

    gesture.change(() => part.change({ x: 1 }));
    document.history.seal();
    gesture.change(() => part.change({ x: 2 }));

    expect(document.history.undoLabel).toBe("Drag");

    gesture.commit();

    expect(countSteps(mocked)).toBe(1);
    expect(part.get("x")).toBe(0);
  });

  it("leaves what can be redone as it was when cancelled", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();
    const { document, part } = mocked;

    set(mocked, { x: 1 });
    document.history.undo();

    const gesture: IEditGesture = document.begin("Drag");

    gesture.change(() => part.change({ x: 5 }));

    expect(document.history.redoLabel).toBeNull();

    gesture.cancel();

    expect(part.get("x")).toBe(0);
    expect(document.history.redoLabel).toBe("Set");
  });

  it.each<[string, (mocked: IMockEditedDocument) => unknown, number]>([
    ["an edit", (mocked) => set(mocked, { y: 1 }), 1],
    ["another gesture", ({ document }) => document.begin("Next"), 1],
    ["an undo", ({ document }) => document.history.undo(), 0],
    ["a save", ({ tool }) => tool.save(), 1],
  ])("is committed by %s, and does nothing after", (_, interrupt, expected) => {
    const mocked: IMockEditedDocument = mockEditedDocument();
    const { document, part } = mocked;
    const gesture: IEditGesture = document.begin("Drag");

    gesture.change(() => part.change({ x: 1 }));
    interrupt(mocked);
    gesture.change(() => part.change({ x: 9 }));
    gesture.cancel();

    expect(part.get("x")).toBe(expected);
  });
});

describe("EditedDocument saves", () => {
  it("undoes past a save to unsaved, and redoes to saved", async () => {
    const mocked: IMockEditedDocument = mockWrittenDocument();
    const { document, tool } = mocked;

    set(mocked, { x: 1 });

    expect(tool.canSave).toBe(true);
    expect(await tool.save()).toBe(true);
    expect(tool.canSave).toBe(false);
    expect(document.source).toEqual({ x: 1, y: 0 });

    document.history.undo();

    expect(document.unsavedCount).toBe(1);

    document.history.redo();

    expect(document.unsavedCount).toBe(0);
  });

  it("holds a written value as saved though the files read back otherwise", async () => {
    const mocked: IMockSaved = mockSavedDocument();

    set(mocked, { x: 0.1234 });

    const saving: Promise<boolean> = mocked.tool.save();

    mocked.answer.resolve({ x: 0.12, y: 0 });

    expect(await saving).toBe(true);
    expect(mocked.part.get("x")).toBe(0.12);
  });

  it("keeps an edit made while it writes", async () => {
    const mocked: IMockSaved = mockSavedDocument();

    set(mocked, { x: 1 });

    const saving: Promise<boolean> = mocked.tool.save();

    expect(mocked.document.isSaving).toBe(true);

    set(mocked, { y: 2 });
    mocked.answer.resolve({ x: 1, y: 0 });

    expect(await saving).toBe(false);
    expect(mocked.part.changes).toEqual({ y: 2 });
    expect(countSteps(mocked)).toBe(2);
  });

  it("keeps an undo made while it writes", async () => {
    const mocked: IMockSaved = mockSavedDocument();

    set(mocked, { x: 1 });

    const saving: Promise<boolean> = mocked.tool.save();

    mocked.document.history.undo();
    mocked.answer.resolve({ x: 1, y: 0 });

    expect(await saving).toBe(false);
    expect(mocked.part.changes).toEqual({ x: 0 });
  });

  it.each<[string, (answer: IDeferred<Nullable<IMockSource>>) => void, boolean]>([
    ["answers nothing", (answer) => answer.resolve(null), false],
    ["is rejected", (answer) => answer.reject(new Error("write failed")), true],
  ])("keeps edits and steps where the write %s", async (_, settle, isThrown) => {
    const mocked: IMockSaved = mockSavedDocument();

    set(mocked, { x: 1, y: 1 });

    const saving: Promise<boolean> = mocked.tool.save();

    mocked.document.history.undo();
    setApart(mocked, { x: 1 });
    settle(mocked.answer);

    await (isThrown ? expect(saving).rejects.toThrow("write failed") : expect(saving).resolves.toBe(false));

    expect(mocked.document.isSaving).toBe(false);
    expect(mocked.tool.canSave).toBe(true);
    expect(mocked.part.changes).toEqual({ x: 1 });
    expect(countSteps(mocked)).toBe(1);
  });

  it("keeps edits and steps where the write throws before it waits for anything", async () => {
    const mocked: IMockEditedDocument = mockEditedDocument({
      write: () => {
        throw new Error("no such sheet");
      },
    });

    set(mocked, { x: 1 });

    await expect(mocked.tool.save()).rejects.toThrow("no such sheet");

    expect(mocked.document.isSaving).toBe(false);
    expect(mocked.document.unsavedCount).toBe(1);
    expect(countSteps(mocked)).toBe(1);
  });

  it.each<[string, (document: EditedDocument<IMockSource>) => void, Nullable<IMockSource>]>([
    ["closed", (document) => document.close(), null],
    ["opened on another subject", (document) => document.open({ x: 40, y: 0 }), { x: 40, y: 0 }],
  ])("lets the save go where the document is %s meanwhile", async (_, leave, source) => {
    const mocked: IMockSaved = mockSavedDocument();

    set(mocked, { x: 1 });

    const saving: Promise<boolean> = mocked.tool.save();

    leave(mocked.document);

    expect(mocked.document.isSaving).toBe(false);

    mocked.answer.resolve({ x: 1, y: 0 });

    expect(await saving).toBe(false);
    expect(mocked.document.source).toEqual(source);
    expect(mocked.document.unsavedCount).toBe(0);
    expect(mocked.document.history.undoLabel).toBeNull();
  });

  it("writes once for a save asked for twice, and never for a source that cannot be written", async () => {
    const write = jest.fn(function* (source: IMockSource): TFlow<Nullable<IMockSource>> {
      yield Promise.resolve();

      return { ...source, x: 1 };
    });
    const mocked: IMockEditedDocument = mockEditedDocument({ canWrite: (source) => source.y === 0, write });

    expect(await mocked.tool.save()).toBe(true);
    expect(write).not.toHaveBeenCalled();

    set(mocked, { x: 1 });
    await Promise.all([mocked.tool.save(), mocked.tool.save()]);

    expect(write).toHaveBeenCalledTimes(1);

    mocked.document.rebase({ x: 1, y: 1 });
    set(mocked, { x: 2 });

    expect(mocked.tool.canSave).toBe(false);
    expect(await mocked.tool.save()).toBe(false);
    expect(write).toHaveBeenCalledTimes(1);
  });
});

describe("EditedDocument read again", () => {
  it("follows the files in what nobody touched, and keeps the steps", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    set(mocked, { x: 1 });
    mocked.document.rebase({ x: 0, y: 5 });

    expect(getValues(mocked)).toMatchObject({ x: 1, y: 5 });
    expect(countSteps(mocked)).toBe(1);
  });

  it("drops the steps where what one touched moved, undone ones included, and keeps the edits", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();

    setApart(mocked, { y: 1 });
    setApart(mocked, { x: 1 });
    mocked.document.history.undo();
    mocked.document.rebase({ x: 4, y: 0 });

    expect(mocked.document.history.undoLabel).toBeNull();
    expect(mocked.document.history.redoLabel).toBeNull();
    expect(getValues(mocked)).toMatchObject({ x: 4, y: 1 });

    mocked.document.rebase({ x: 4, y: 1 });

    expect(mocked.document.unsavedCount).toBe(0);
  });

  it("lets go of an edit no longer made of what the files hold, unless a save is writing it", async () => {
    // As a texture encoded from pixels its file no longer holds: kept, a save would write them over the change.
    const answer: IDeferred<Nullable<IMockSource>> = deferred();
    const mocked: IMockEditedDocument = mockEditedDocument(
      {
        *write(): TFlow<Nullable<IMockSource>> {
          return yield* call(answer.promise);
        },
      },
      { isCurrent: (_value: unknown, source: IMockSource) => source.y === 0 }
    );

    set(mocked, { x: 1 });
    mocked.document.rebase({ x: 0, y: 1 });

    expect(mocked.part.changes).toEqual({});

    mocked.document.rebase({ x: 0, y: 0 });
    set(mocked, { x: 1 });

    const saving: Promise<boolean> = mocked.tool.save();

    mocked.document.rebase({ x: 0, y: 1 });

    expect(mocked.part.changes).toEqual({ x: 1 });

    answer.resolve({ x: 1, y: 0 });

    expect(await saving).toBe(true);
    expect(mocked.document.unsavedCount).toBe(0);
  });

  it("takes what moves while it writes for its own, unless nothing was written after all", async () => {
    const written: IMockSaved = mockSavedDocument();

    set(written, { x: 1 });

    const saving: Promise<boolean> = written.tool.save();

    written.document.rebase({ x: 1, y: 0 });
    written.answer.resolve({ x: 1, y: 0 });

    expect(await saving).toBe(true);
    expect(written.document.history.undoLabel).toBe("Set");

    const refused: IMockSaved = mockSavedDocument();

    set(refused, { x: 1 });

    const refusing: Promise<boolean> = refused.tool.save();

    refused.document.rebase({ x: 9, y: 0 });
    refused.answer.resolve(null);

    expect(await refusing).toBe(false);
    expect(refused.part.changes).toEqual({ x: 1 });
    expect(refused.document.history.undoLabel).toBeNull();
  });

  it("names every value a step or an edit can still bring back, and lets go of those a new step cuts off", () => {
    const mocked: IMockEditedDocument = mockEditedDocument();
    const { document, part } = mocked;
    const reached: Array<Array<number>> = [];
    const stop = reaction(
      () => [...new Set(part.getReached("x"))].sort(),
      (values: Array<number>) => reached.push(values)
    );

    setApart(mocked, { x: 1 });
    setApart(mocked, { x: 2 });

    expect(reached.at(-1)).toEqual([0, 1, 2]);

    document.history.undo();
    document.history.undo();

    expect(reached.at(-1)).toEqual([0, 1, 2]);

    setApart(mocked, { x: 5 });

    expect(reached.at(-1)).toEqual([0, 5]);

    stop();
  });
});
