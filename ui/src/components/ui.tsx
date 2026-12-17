// Basic components in the shadcn/ui style (Radix primitives + Tailwind).
import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { Info } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Dialog as D, Direction, Progress as P, Switch as S, Tabs as T, Tooltip as Tt } from "radix-ui";
import { direction } from "@/i18n";
import { cn } from "@/lib/utils";

/// Once at the root of the app: how long the pointer rests before a tip opens. A tip closes as
/// soon as the pointer leaves what opens it, even onto the tip itself: an open tip over a tab or
/// a button must not catch the click meant for them (asked by the author, 25-nov). Also the
/// direction of the writing for every Radix component (Arabic and Hebrew, right to left).
export function TipProvider({ children }: { children: React.ReactNode }) {
  const { i18n } = useTranslation();
  return (
    <Direction.Provider dir={direction(i18n.language)}>
      <Tt.Provider delayDuration={300} skipDelayDuration={300} disableHoverableContent>
        {children}
      </Tt.Provider>
    </Direction.Provider>
  );
}

/// The box of a tip: theme colours, readable on a 4K television at 225 %, never printed.
export function TipContent({ children, side = "top" }: { children: React.ReactNode; side?: "top" | "right" | "bottom" | "left" }) {
  return (
    <Tt.Portal>
      <Tt.Content
        side={side}
        sideOffset={6}
        collisionPadding={8}
        className="no-print z-50 max-w-xs rounded-md border bg-popover px-3 py-2 text-start text-sm font-normal leading-snug text-popover-foreground shadow-md data-[state=delayed-open]:animate-in data-[state=delayed-open]:fade-in-0"
      >
        {children}
      </Tt.Content>
    </Tt.Portal>
  );
}

/// A short explanation shown when the pointer rests on `children` (or when it gets the focus).
/// Without `text` the children are drawn as they are. `cursor` marks text that is not a button.
export function Tip({ text, children, cursor = true }: { text?: React.ReactNode; children: React.ReactNode; cursor?: boolean }) {
  if (!text) return <>{children}</>;
  return (
    <Tt.Root>
      <Tt.Trigger asChild className={cursor ? "cursor-help" : undefined}>
        {React.isValidElement(children) ? children : <span>{children}</span>}
      </Tt.Trigger>
      <TipContent>{text}</TipContent>
    </Tt.Root>
  );
}

/// A small «i» that explains what it stands next to (a figure, a legend) on hover. Never printed:
/// the page prints the full text itself.
export function InfoTip({ text }: { text: React.ReactNode }) {
  return (
    <Tip text={text}>
      <span tabIndex={0} role="img" aria-label={typeof text === "string" ? text : undefined} className="no-print inline-flex shrink-0 text-muted-foreground hover:text-foreground">
        <Info className="size-4" />
      </span>
    </Tip>
  );
}

/// A closed box (`<details>`) whose content is made only the first time it is opened: a page
/// with a long table closed in every card spent most of its time making tables nobody had
/// opened. `open` opens it from the start, with its content (on paper). The content is made in
/// the same click that opens it, so it never shows empty.
export function LazyDetails({ open, summary, className, children }: { open?: boolean; summary: React.ReactNode; className?: string; children: () => React.ReactNode }) {
  const [opened, setOpened] = React.useState(false);
  return (
    <details className={className} open={open || undefined} onToggle={(e) => e.currentTarget.open && setOpened(true)}>
      <summary className="cursor-pointer" onClick={() => setOpened(true)}>
        {summary}
      </summary>
      {(open || opened) && children()}
    </details>
  );
}

const buttonVariants = cva(
  "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium transition-colors disabled:pointer-events-none disabled:opacity-50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring [&_svg]:size-4 [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        default: "bg-primary text-primary-foreground hover:bg-primary/90",
        secondary: "bg-secondary text-secondary-foreground hover:bg-secondary/80",
        outline: "border bg-card hover:bg-accent",
        ghost: "hover:bg-accent",
        destructive: "bg-destructive text-white hover:bg-destructive/90",
        link: "text-primary underline-offset-4 hover:underline px-0",
      },
      size: {
        default: "h-9 px-4 py-2",
        sm: "h-8 px-3 text-xs",
        lg: "h-11 px-6 text-base",
        icon: "size-9",
      },
    },
    defaultVariants: { variant: "default", size: "default" },
  },
);

export function Button({
  className,
  variant,
  size,
  ...props
}: React.ComponentProps<"button"> & VariantProps<typeof buttonVariants>) {
  return <button className={cn(buttonVariants({ variant, size }), className)} {...props} />;
}

export function Card({ className, ...props }: React.ComponentProps<"div">) {
  return <div className={cn("rounded-xl border bg-card text-card-foreground shadow-sm", className)} {...props} />;
}
export function CardHeader({ className, ...props }: React.ComponentProps<"div">) {
  return <div className={cn("flex flex-col gap-1.5 p-5 pb-3", className)} {...props} />;
}
export function CardTitle({ className, ...props }: React.ComponentProps<"h3">) {
  return <h3 className={cn("font-semibold leading-tight", className)} {...props} />;
}
export function CardDescription({ className, ...props }: React.ComponentProps<"p">) {
  return <p className={cn("text-sm text-muted-foreground", className)} {...props} />;
}
export function CardContent({ className, ...props }: React.ComponentProps<"div">) {
  return <div className={cn("p-5 pt-0", className)} {...props} />;
}

const badgeVariants = cva("inline-flex items-center gap-1 rounded-md border px-2 py-0.5 text-xs font-medium whitespace-nowrap", {
  variants: {
    variant: {
      default: "border-transparent bg-primary text-primary-foreground",
      secondary: "border-transparent bg-secondary text-secondary-foreground",
      outline: "text-foreground",
      good: "border-transparent bg-good/15 text-good",
      fair: "border-transparent bg-fair/20 text-[color-mix(in_oklch,var(--fair),black_35%)] dark:text-fair",
      poor: "border-transparent bg-poor/15 text-poor",
      // Result counts on tabs: they must stand out.
      count: "border-transparent bg-transparent px-0 font-[inherit] text-[length:inherit] text-yellow-600 dark:text-yellow-300",
    },
  },
  defaultVariants: { variant: "default" },
});

export function Badge({ className, variant, tip, ...props }: React.ComponentProps<"span"> & VariantProps<typeof badgeVariants> & { tip?: React.ReactNode }) {
  const badge = <span className={cn(badgeVariants({ variant }), className)} {...props} />;
  return tip ? <Tip text={tip}>{badge}</Tip> : badge;
}

export function Progress({ value, className }: { value: number | null; className?: string }) {
  return (
    <P.Root className={cn("relative h-2 w-full overflow-hidden rounded-full bg-secondary", className)} value={value ?? undefined}>
      <P.Indicator
        className={cn("h-full bg-primary transition-transform", value === null && "w-1/3 animate-pulse")}
        style={value === null ? undefined : { transform: `translateX(-${100 - value}%)` }}
      />
    </P.Root>
  );
}

export function Switch({ className, ...props }: React.ComponentProps<typeof S.Root>) {
  return (
    <S.Root
      className={cn(
        "peer inline-flex h-5 w-9 shrink-0 cursor-pointer items-center rounded-full border-2 border-transparent transition-colors data-[state=checked]:bg-primary data-[state=unchecked]:bg-input",
        className,
      )}
      {...props}
    >
      <S.Thumb className="pointer-events-none block size-4 rounded-full bg-background shadow transition-transform data-[state=checked]:translate-x-4 data-[state=unchecked]:translate-x-0 rtl:data-[state=checked]:-translate-x-4" />
    </S.Root>
  );
}

export const Tabs = T.Root;
export function TabsList({ className, ...props }: React.ComponentProps<typeof T.List>) {
  return <T.List className={cn("inline-flex flex-wrap gap-1 rounded-lg bg-muted p-1", className)} {...props} />;
}
export function TabsTrigger({ className, tip, children, ...props }: React.ComponentProps<typeof T.Trigger> & { tip?: React.ReactNode }) {
  const cls = cn(
    "inline-flex items-center gap-2 rounded-md px-3 py-1.5 text-sm font-medium text-muted-foreground transition-colors data-[state=active]:bg-card data-[state=active]:text-foreground data-[state=active]:shadow-sm",
    className,
  );
  if (!tip)
    return (
      <T.Trigger className={cls} {...props}>
        {children}
      </T.Trigger>
    );
  // The tab is the tip's trigger: one button, so the arrow keys and the tab's own `data-state`
  // (active or not, which its colours use) keep working; the tip's `data-state` is overridden.
  return (
    <Tt.Root>
      <T.Trigger asChild className={cls} {...props}>
        <Tt.Trigger>{children}</Tt.Trigger>
      </T.Trigger>
      <TipContent>{tip}</TipContent>
    </Tt.Root>
  );
}
export function TabsContent({ className, ...props }: React.ComponentProps<typeof T.Content>) {
  // With the keyboard (Tab) the panel takes the focus: a ring says where it is (9-dic); not with the mouse.
  return <T.Content className={cn("mt-4 rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background", className)} {...props} />;
}

export function Dialog({
  open,
  onOpenChange,
  title,
  children,
  footer,
  dismissable = true,
  outsideCloses = dismissable,
}: {
  open: boolean;
  onOpenChange?: (o: boolean) => void;
  title: React.ReactNode;
  children: React.ReactNode;
  footer?: React.ReactNode;
  dismissable?: boolean;
  /** False for a form: a stray click outside must not close it and lose what was typed. */
  outsideCloses?: boolean;
}) {
  return (
    <D.Root open={open} onOpenChange={onOpenChange}>
      <D.Portal>
        <D.Overlay className="fixed inset-0 z-50 bg-black/50 data-[state=open]:animate-in data-[state=open]:fade-in-0" />
        <D.Content
          onEscapeKeyDown={(e) => !dismissable && e.preventDefault()}
          onPointerDownOutside={(e) => !outsideCloses && e.preventDefault()}
          className="fixed left-1/2 top-1/2 z-50 flex max-h-[90vh] w-[min(42rem,calc(100vw-2rem))] -translate-x-1/2 -translate-y-1/2 flex-col gap-4 rounded-xl border bg-card p-6 shadow-lg"
        >
          <D.Title className="text-lg font-semibold">{title}</D.Title>
          <D.Description asChild>
            <div className="overflow-y-auto text-sm leading-relaxed">{children}</div>
          </D.Description>
          {footer && <div className="flex flex-wrap justify-end gap-2">{footer}</div>}
        </D.Content>
      </D.Portal>
    </D.Root>
  );
}

export function Input({ className, ...props }: React.ComponentProps<"input">) {
  return (
    <input
      className={cn(
        "h-9 w-full rounded-md border bg-card px-3 text-sm shadow-xs outline-none placeholder:text-muted-foreground focus-visible:ring-2 focus-visible:ring-ring",
        className,
      )}
      {...props}
    />
  );
}

export function Select({ className, ...props }: React.ComponentProps<"select">) {
  return (
    <select
      className={cn("h-9 rounded-md border bg-card px-2 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring", className)}
      {...props}
    />
  );
}
