// A notice in one line, with the long explanation on hover (asked by the author, 25-nov: boxes
// of half a screen are not read). On paper there is no mouse, so the explanation prints in full.
import * as React from "react";

export function ShortNote({
  short,
  more,
  detail,
  className = "border-primary/40 bg-primary/10",
  plain = false,
  printOnly,
}: {
  /** The one line that is always shown. */
  short: React.ReactNode;
  /** The link that opens the explanation («Por qué», «Detalle»…). */
  more: string;
  /** The long explanation. */
  detail: React.ReactNode;
  /** Border and background of the box. */
  className?: string;
  /** A small grey note instead of a box. */
  plain?: boolean;
  /** Printed after the explanation but left out of the hover, to keep it short. */
  printOnly?: React.ReactNode;
}) {
  return (
    // The explanation opens under the whole note and as wide as it, so it never leaves the screen.
    <div className={plain ? "relative text-xs text-muted-foreground" : `relative rounded-lg border p-3 text-sm ${className}`}>
      <p>
        {short}{" "}
        <span className="no-print group inline-block">
          <span tabIndex={0} className="cursor-help text-muted-foreground underline decoration-dotted underline-offset-2">
            {more}
          </span>
          <span
            role="tooltip"
            className="invisible absolute top-full right-0 left-0 z-30 mt-1 min-w-[16rem] space-y-1 rounded-md border bg-popover p-3 text-xs text-popover-foreground shadow-lg group-focus-within:visible group-hover:visible"
          >
            {detail}
          </span>
        </span>
      </p>
      <div className="print-only space-y-1 pt-1 text-xs">
        {detail}
        {printOnly}
      </div>
    </div>
  );
}

/// A long text with paragraphs separated by blank lines, as blocks.
export function Paragraphs({ text }: { text: string }) {
  return (
    <>
      {text.split("\n\n").map((p, i) => (
        <span key={i} className="block">
          {p}
        </span>
      ))}
    </>
  );
}
