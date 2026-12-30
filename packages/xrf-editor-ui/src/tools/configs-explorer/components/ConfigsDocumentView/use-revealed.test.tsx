import { describe, expect, it } from "@jest/globals";
import { act } from "@testing-library/react";
import { Container } from "@wirestate/core";
import { Nullable } from "@xrf/types";
import { ReactElement } from "react";

import { mockContainer } from "@/fixtures/utils/container";
import { renderWithProviders } from "@/fixtures/utils/render";
import { useRevealed } from "@/tools/configs-explorer/components/ConfigsDocumentView/use-revealed";
import { TConfigsReveal } from "@/tools/configs-explorer/lib/reveal";
import { ConfigsDocumentService } from "@/tools/configs-explorer/services/configs-document";
import { ConfigsFindingsService } from "@/tools/configs-explorer/services/configs-findings";
import { ConfigsProjectService } from "@/tools/configs-explorer/services/configs-project";
import { ConfigsResolvedService } from "@/tools/configs-explorer/services/configs-resolved";
import { ConfigsSchemaService } from "@/tools/configs-explorer/services/configs-schema";

function revealedName(reveal: Nullable<TConfigsReveal>): Nullable<string> {
  return reveal?.kind === "section" ? reveal.section : null;
}

interface IRevealProbeProps {
  seen: Array<Nullable<string>>;
}

/**
 * A component, not `renderHook`: the build wraps only components in `observer()`, which subscribes to observables.
 */
function RevealProbe({ seen }: IRevealProbeProps): ReactElement {
  seen.push(revealedName(useRevealed()));

  return <div />;
}

describe("useRevealed", () => {
  it("hands a request over once and spends it, so the same section can be asked for again", () => {
    const container: Container = mockContainer([
      ConfigsProjectService,
      ConfigsDocumentService,
      ConfigsFindingsService,
      ConfigsResolvedService,
      ConfigsSchemaService,
    ]);
    const documentService: ConfigsDocumentService = container.get(ConfigsDocumentService);
    const seen: Array<Nullable<string>> = [];

    renderWithProviders(<RevealProbe seen={seen} />, { container });

    act(() => documentService.revealSection("wpn_ak74"));

    expect(seen).toContain("wpn_ak74");
    // A reveal is a request, so it is cleared once used.
    expect(documentService.revealed).toBeNull();
    expect(seen[seen.length - 1]).toBeNull();

    // A second click on the same row changes the prop only because the first reveal was cleared.
    act(() => documentService.revealSection("wpn_ak74"));

    expect(seen.filter((section: Nullable<string>) => section === "wpn_ak74")).toHaveLength(2);
  });
});
