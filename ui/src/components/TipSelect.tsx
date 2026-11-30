// A drop-down list whose options can each carry a short explanation, shown as a tip when the
// pointer rests on the option or the keyboard reaches it (a native <select> cannot show one
// per option). The closed list shows the tip of the option chosen. Radix Select + Tooltip.
import * as React from "react";
import { Select as Sl, Tooltip as Tt } from "radix-ui";
import { Check, ChevronDown } from "lucide-react";
import { TipContent } from "@/components/ui";
import { cn } from "@/lib/utils";

export type TipOption = { value: string; label: string; tip?: React.ReactNode };

export function TipSelect({
  id,
  value,
  options,
  onChange,
  label,
  className,
}: {
  id?: string;
  value: string;
  options: TipOption[];
  onChange: (value: string) => void;
  /// Accessible name, when there is no <label htmlFor={id}>.
  label?: string;
  className?: string;
}) {
  const chosen = options.find((o) => o.value === value);
  const trigger = (
    <Sl.Trigger
      id={id}
      aria-label={label}
      className={cn(
        "inline-flex h-9 max-w-full items-center justify-between gap-2 rounded-md border bg-background px-2 text-left text-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
        className,
      )}
    >
      <span className="truncate">
        <Sl.Value />
      </span>
      <Sl.Icon asChild>
        <ChevronDown className="size-4 shrink-0 opacity-60" />
      </Sl.Icon>
    </Sl.Trigger>
  );
  return (
    <Sl.Root value={value} onValueChange={onChange}>
      {chosen?.tip ? (
        <Tt.Root>
          <Tt.Trigger asChild>{trigger}</Tt.Trigger>
          <TipContent>{chosen.tip}</TipContent>
        </Tt.Root>
      ) : (
        trigger
      )}
      <Sl.Portal>
        <Sl.Content
          position="popper"
          sideOffset={4}
          className="no-print z-50 max-h-[var(--radix-select-content-available-height)] min-w-[var(--radix-select-trigger-width)] overflow-hidden rounded-md border bg-popover text-popover-foreground shadow-md"
        >
          <Sl.Viewport className="p-1">
            {options.map((o) => (
              <Option key={o.value} o={o} />
            ))}
          </Sl.Viewport>
        </Sl.Content>
      </Sl.Portal>
    </Sl.Root>
  );
}

/// The list with its name in front («Zona», «Época», «Variante»…), for the selectors under a globe.
export function TipSelectField({
  label,
  value,
  options,
  onChange,
  className,
}: {
  label: string;
  value: string;
  options: TipOption[];
  onChange: (value: string) => void;
  className?: string;
}) {
  const id = React.useId();
  return (
    <div className={cn("flex flex-wrap items-center gap-2", className)}>
      <label htmlFor={id} className="text-sm font-medium">
        {label}
      </label>
      <TipSelect id={id} value={value} options={options} onChange={onChange} />
    </div>
  );
}

function Option({ o }: { o: TipOption }) {
  const item = (
    <Sl.Item
      value={o.value}
      className="relative flex cursor-default select-none items-center rounded-sm py-1.5 pr-3 pl-7 text-sm outline-none data-[highlighted]:bg-accent data-[state=checked]:font-medium"
    >
      <Sl.ItemIndicator className="absolute left-2 inline-flex">
        <Check className="size-4" />
      </Sl.ItemIndicator>
      <Sl.ItemText>{o.label}</Sl.ItemText>
    </Sl.Item>
  );
  if (!o.tip) return item;
  return (
    <Tt.Root>
      <Tt.Trigger asChild>{item}</Tt.Trigger>
      <TipContent side="right">{o.tip}</TipContent>
    </Tt.Root>
  );
}
