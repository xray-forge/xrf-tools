import { useInjection } from "@wirestate/react";
import { Nullable, Optional } from "@xrf/types";
import { EditorFilterInput } from "@xrf/ui/editor/filter-input";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { KeyboardEvent, ReactElement, useRef } from "react";

import { formatChord, parseChord } from "@/core/keybinds";
import { KeymapService } from "@/core/keybinds/services/keymap.service";
import { FOCUS_SEARCH_KEYBIND_COMMAND } from "@/core/search/commands";
import { useSearchFocusTarget } from "@/core/search/lib";

import { EditorPanelHeader } from "./EditorPanelHeader";

interface IEditorSearchHeaderProps extends BaseComponentProps {
  /** Heading of the panel. */
  title: string;
  count: number;
  query: string;
  placeholder: string;
  /** Accessible name of the search field. */
  ariaLabel: string;
  onClear: () => void;
  /** Handles keys pressed in the search field, so it can drive the result list without losing focus. */
  onKeyDown?: (event: KeyboardEvent<HTMLElement>) => void;
  onQueryChange: (query: string) => void;
}

/**
 * Panel heading with a search field, for a long nav list.
 */
export function EditorSearchHeader({
  "data-testid": dataTestId,
  id,
  className,
  title,
  count,
  query,
  placeholder,
  ariaLabel,
  onClear,
  onKeyDown,
  onQueryChange,
}: IEditorSearchHeaderProps): ReactElement {
  const keymapService: KeymapService = useInjection(KeymapService);

  const inputRef = useRef<Nullable<HTMLInputElement>>(null);
  // Undefined when no handler on this screen answers the chord, so no false hint is shown.
  const chord: Optional<string> = keymapService.getReachableChords(FOCUS_SEARCH_KEYBIND_COMMAND).at(0);

  useSearchFocusTarget(inputRef);

  return (
    <EditorPanelHeader data-testid={dataTestId} id={id} className={className} title={title} caption={count}>
      <EditorFilterInput
        ariaLabel={ariaLabel}
        inputRef={inputRef}
        chord={chord ? formatChord(parseChord(chord)) : undefined}
        query={query}
        placeholder={placeholder}
        onClear={onClear}
        onKeyDown={onKeyDown}
        onQueryChange={onQueryChange}
      />
    </EditorPanelHeader>
  );
}
