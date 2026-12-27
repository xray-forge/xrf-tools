import { DialogDescriptor, DialogElementDescriptor, DialogPhraseDescriptor } from "@xrf/ipc/types/xrf-dialog";
import { Nullable } from "@xrf/types";
import { layoutGraphNodes, TGraphEdge, TGraphNode } from "@xrf/ui/graph";

/**
 * Node kinds of the dialog canvas.
 */
export enum EDialogGraphNodeType {
  DIALOG = "dialog",
  PHRASE = "phrase",
}

/**
 * Id of the dialog's own node. Phrase ids never contain `:`, so none equals it.
 */
export const DIALOG_NODE_ID: string = "dialog:root";

/**
 * Phrase the engine starts every conversation at.
 */
const ENTRY_PHRASE_ID: string = "0";

/**
 * Element kinds shown as badges on a node.
 *
 * `text` and `next` are left out because the node shows them as its label and edges, and `container` because it is only
 * structure.
 */
const BADGE_KINDS: ReadonlySet<DialogElementDescriptor["kind"]> = new Set<DialogElementDescriptor["kind"]>([
  "action",
  "disableInfo",
  "dontHasInfo",
  "giveInfo",
  "hasInfo",
  "initFunc",
  "isFinal",
  "precondition",
  "scriptText",
]);

export interface IDialogGraphNodeData extends Record<string, unknown> {
  /** Resolved text, or the text key when nothing resolved it. */
  label: string;
  /** Whether `label` is not resolved text. */
  isUnresolved: boolean;
  /** Phrase id, or the dialog id on the dialog's node. */
  name: string;
  /** Names of the badged elements, in document order, repeats included. */
  badges: Array<string>;
  /** Whether the phrase says `is_final`. */
  isFinal: boolean;
  /**
   * Whether the conversation can end here: the phrase says `is_final` or leads nowhere, and the engine closes the
   * dialog either way.
   *
   * Leading nowhere is not a defect: 36–40% of the phrases in the reference trees end that way, and only 1–2% say
   * `is_final`.
   */
  isTerminal: boolean;
  /** Whether another phrase leads here, or the dialog itself, as it does to the entry phrase. */
  hasIncoming: boolean;
}

export interface IDialogGraph {
  nodes: Array<TGraphNode<IDialogGraphNodeData>>;
  edges: Array<TGraphEdge>;
}

/**
 * Lists the names of the elements shown as badges, in document order, repeats included.
 */
function toBadges(elements: ReadonlyArray<DialogElementDescriptor>): Array<string> {
  return elements
    .filter((element: DialogElementDescriptor) => BADGE_KINDS.has(element.kind))
    .map((element: DialogElementDescriptor) => element.name);
}

/**
 * Returns the label of a phrase: its resolved text, else its text key, else a note that script builds it.
 */
function toLabel(phrase: DialogPhraseDescriptor): { label: string; isUnresolved: boolean } {
  if (phrase.text) {
    return { isUnresolved: false, label: phrase.text };
  }

  if (phrase.textKey) {
    return { isUnresolved: true, label: phrase.textKey };
  }

  return { isUnresolved: true, label: "(built from script)" };
}

/**
 * Builds the graph of a dialog, laid out for its canvas.
 *
 * A phrase nothing leads to gets no edge, so it is laid out apart and does not look reachable.
 *
 * @param dialog - Dialog to draw, or null for an empty graph.
 * @returns Nodes with computed positions, and their edges.
 */
export function buildDialogGraph(dialog: Nullable<DialogDescriptor>): IDialogGraph {
  if (!dialog) {
    return { edges: [], nodes: [] };
  }

  const phrases: ReadonlyArray<DialogPhraseDescriptor> = dialog.phrases;
  const declared: ReadonlySet<string> = new Set(phrases.map((phrase: DialogPhraseDescriptor) => phrase.id));
  const referenced: Set<string> = new Set<string>();
  const edges: Array<TGraphEdge> = [];

  for (const phrase of phrases) {
    phrase.next.forEach((target: string, index: number) => {
      referenced.add(target);

      // The canvas cannot draw an edge to a phrase the dialog does not declare; gamedata verification reports it.
      if (!declared.has(target)) {
        return;
      }

      edges.push({
        id: `${phrase.id}->${target}#${index}`,
        // A single option needs no number.
        label: phrase.next.length > 1 ? String(index + 1) : undefined,
        source: phrase.id,
        target,
      });
    });
  }

  // The dialog's node carries the conditions of the whole conversation.
  const nodes: Array<TGraphNode<IDialogGraphNodeData>> = [
    {
      data: {
        badges: toBadges(dialog.elements),
        hasIncoming: false,
        isTerminal: false,
        isFinal: false,
        isUnresolved: false,
        label: dialog.id,
        name: dialog.id,
      },
      id: DIALOG_NODE_ID,
      position: { x: 0, y: 0 },
      type: EDialogGraphNodeType.DIALOG,
    },
    // Document order keeps the layout of unconnected phrases stable.
    ...phrases.map((phrase: DialogPhraseDescriptor) => ({
      data: {
        badges: toBadges(phrase.elements),
        hasIncoming: phrase.id === ENTRY_PHRASE_ID || referenced.has(phrase.id),
        isFinal: phrase.isFinal,
        isTerminal: phrase.isFinal || !phrase.next.length,
        name: phrase.id,
        ...toLabel(phrase),
      },
      id: phrase.id,
      position: { x: 0, y: 0 },
      type: EDialogGraphNodeType.PHRASE,
    })),
  ];

  // A dialog that builds its phrases from script declares no entry phrase, so its node stays alone.
  if (declared.has(ENTRY_PHRASE_ID)) {
    edges.unshift({ id: `${DIALOG_NODE_ID}->${ENTRY_PHRASE_ID}`, source: DIALOG_NODE_ID, target: ENTRY_PHRASE_ID });
  }

  return { edges, nodes: layoutGraphNodes(nodes, edges) };
}
