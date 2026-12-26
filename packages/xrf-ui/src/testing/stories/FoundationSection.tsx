import { ReactElement, ReactNode } from "react";

interface IFoundationSectionProps {
  title: string;
  /** Purpose of the section's values and the rule they follow. */
  description: string;
  children: ReactNode;
}

/**
 * Section of a foundation page: a heading, a description and the specimens.
 */
export function FoundationSection({ title, description, children }: IFoundationSectionProps): ReactElement {
  return (
    <section className={"flex max-w-reading flex-col gap-3"}>
      <div>
        <h2 className={"text-base font-semibold"}>{title}</h2>
        <p className={"text-sm text-text-secondary"}>{description}</p>
      </div>

      {children}
    </section>
  );
}
