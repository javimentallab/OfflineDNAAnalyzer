// Password of the saved analysis: create it, give it when the program opens, change it, and
// encrypt an analysis kept in plain text by earlier versions.
import * as React from "react";
import { useTranslation } from "react-i18next";
import { KeyRound, Loader2, Lock, LockOpen, TriangleAlert } from "lucide-react";
import i18n, { systemLanguage } from "@/i18n";
import { api, isUiError } from "@/lib/api";
import { useVaultStatus, vaultApi, vaultChanged, vaultMode, type VaultStatus } from "@/lib/vault";
import { Button, Dialog, Input, Switch } from "@/components/ui";

function useErrorText() {
  const { t } = useTranslation();
  return (e: unknown) => (isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
}

function ForgetWarning() {
  const { t } = useTranslation();
  return (
    <p className="flex gap-2 rounded-md border border-amber-500/50 bg-amber-500/10 p-3">
      <TriangleAlert className="mt-0.5 size-4 shrink-0 text-amber-600" />
      <span>{t("vault.forget_warning")}</span>
    </p>
  );
}

/** A new password, typed twice. `value` is null while it is not valid. */
function NewPassword({ min, onChange, label }: { min: number; onChange: (v: string | null) => void; label?: string }) {
  const { t } = useTranslation();
  const [a, setA] = React.useState("");
  const [b, setB] = React.useState("");
  const short = [...a].length < min;
  const differ = a !== b;
  React.useEffect(() => onChange(!short && !differ ? a : null), [a, short, differ, onChange]);
  return (
    <div className="space-y-2">
      <label className="block space-y-1">
        <span className="text-xs font-medium">{label ?? t("vault.password")}</span>
        <Input type="password" autoComplete="new-password" value={a} onChange={(e) => setA(e.target.value)} autoFocus />
      </label>
      <label className="block space-y-1">
        <span className="text-xs font-medium">{t("vault.repeat")}</span>
        <Input type="password" autoComplete="new-password" value={b} onChange={(e) => setB(e.target.value)} />
      </label>
      {/* Too short or not the same: in the colour of an error, not as a quiet hint. */}
      <p className={(a && short) || (b && differ) ? "text-xs text-destructive" : "text-xs text-muted-foreground"}>
        {a && short ? t("vault.too_short", { n: min }) : b && differ ? t("vault.mismatch") : t("vault.min_length", { n: min })}
      </p>
    </div>
  );
}

/**
 * Turn on keeping the analysis: create a password (or, if the person insists, keep it without
 * one). Also used to encrypt what is kept in plain text.
 */
function SetupDialog({
  open,
  onClose,
  onDone,
  min,
  migrate,
}: {
  open: boolean;
  onClose: () => void;
  onDone: () => void;
  min: number;
  /** Encrypting an analysis already kept in plain text. */
  migrate?: "legacy" | "plain";
}) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const [password, setPassword] = React.useState<string | null>(null);
  const [plainOpen, setPlainOpen] = React.useState(false);
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const enable = async (p: string | null) => {
    setBusy(true);
    setError(null);
    try {
      await vaultApi.enable(p);
      vaultChanged();
      onDone();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <Dialog
      open={open}
      onOpenChange={(o) => !o && !busy && onClose()}
      outsideCloses={false}
      title={migrate === "legacy" ? t("vault.migrate_title") : t("vault.setup_title")}
      footer={
        <>
          {migrate === "legacy" && (
            <Button variant="ghost" disabled={busy} onClick={onClose}>
              {t("vault.later")}
            </Button>
          )}
          {migrate !== "legacy" && (
            <Button variant="ghost" disabled={busy} onClick={onClose}>
              {t("vault.cancel")}
            </Button>
          )}
          {!plainOpen && (
            <Button disabled={!password || busy} onClick={() => password && void enable(password)}>
              {busy ? <Loader2 className="animate-spin" /> : <Lock />}
              {busy ? t("vault.working") : t("vault.save_encrypted")}
            </Button>
          )}
        </>
      }
    >
      <form
        className="space-y-4"
        onSubmit={(e) => {
          e.preventDefault();
          if (password && !busy) void enable(password);
        }}
      >
        <p>{migrate === "legacy" ? t("vault.migrate_intro") : t("vault.setup_intro")}</p>
        {/* Choosing «without a password», the password fields go: the dialog did not fit. */}
        {!plainOpen && <ForgetWarning />}
        {!plainOpen && <NewPassword min={min} onChange={setPassword} />}
        {error && <p className="text-destructive">{error}</p>}
        <button type="submit" hidden />
        {migrate !== "plain" && (
          <div className="space-y-2 border-t pt-3">
            {!plainOpen ? (
              <button type="button" className="text-xs text-muted-foreground underline" onClick={() => {
                  setPlainOpen(true);
                  setPassword(null);
                }}>
                {migrate === "legacy" ? t("vault.migrate_plain") : t("vault.plain_show")}
              </button>
            ) : (
              <div className="space-y-2 rounded-md border border-dashed p-3 text-xs">
                <p>{t("vault.plain_warning")}</p>
                <Button type="button" variant="outline" size="sm" disabled={busy} onClick={() => void enable(null)}>
                  <LockOpen /> {t("vault.plain_confirm")}
                </Button>
              </div>
            )}
          </div>
        )}
      </form>
    </Dialog>
  );
}

function ChangeDialog({ open, onClose, min }: { open: boolean; onClose: () => void; min: number }) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const [current, setCurrent] = React.useState("");
  const [next, setNext] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const change = async () => {
    if (!next || !current || busy) return;
    setBusy(true);
    setError(null);
    try {
      await vaultApi.changePassword(current, next);
      vaultChanged();
      onClose();
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <Dialog
      open={open}
      onOpenChange={(o) => !o && !busy && onClose()}
      outsideCloses={false}
      title={t("vault.change_title")}
      footer={
        <>
          <Button variant="ghost" disabled={busy} onClick={onClose}>
            {t("vault.cancel")}
          </Button>
          <Button disabled={!next || !current || busy} onClick={() => void change()}>
            {busy ? <Loader2 className="animate-spin" /> : <KeyRound />}
            {busy ? t("vault.working") : t("vault.change")}
          </Button>
        </>
      }
    >
      <form
        className="space-y-4"
        onSubmit={(e) => {
          e.preventDefault();
          void change();
        }}
      >
        <label className="block space-y-1">
          <span className="text-xs font-medium">{t("vault.current")}</span>
          <Input type="password" autoComplete="current-password" value={current} onChange={(e) => setCurrent(e.target.value)} autoFocus />
        </label>
        <NewPassword min={min} onChange={setNext} label={t("vault.new")} />
        <ForgetWarning />
        {error && <p className="text-destructive">{error}</p>}
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}

/** The switch of the "Your file" page, with the state of the password and its buttons. */
export function KeepAnalysisControl({ keep, onChanged }: { keep: boolean; onChanged: () => Promise<void> | void }) {
  const { t } = useTranslation();
  const [status, refresh] = useVaultStatus();
  const [dialog, setDialog] = React.useState<"setup" | "change" | "off" | "plain" | null>(null);
  const mode = status ? vaultMode(status) : "off";
  // Without the password: what is kept is deleted with its key and kept again, from what is on
  // screen, without encryption (there was no way back but switching the option off and on).
  const removePassword = async () => {
    setDialog(null);
    await api.setKeepAnalysis(false);
    // The settings are reloaded with keeping off, so that switching it on again below is a
    // change the app sees and it saves what is on screen at once (without this, nothing was
    // written until the next result).
    await onChanged();
    await vaultApi.enable(null);
    vaultChanged();
    refresh();
    await onChanged();
  };
  const turnOff = async () => {
    setDialog(null);
    await api.setKeepAnalysis(false);
    vaultChanged();
    await onChanged();
  };
  const min = status?.min_password ?? 8;
  const done = async () => {
    setDialog(null);
    refresh();
    await onChanged();
  };
  return (
    <>
      {/* Only the switch and its name toggle it (a label as wide as the card turned it off with
          stray clicks), and turning it off asks first: it deletes what is kept. */}
      <label className="inline-flex w-fit items-center gap-3 text-sm font-medium">
        <Switch
          checked={keep}
          onCheckedChange={(v) => setDialog(v ? "setup" : "off")}
        />
        {t("home.keep")}
      </label>
      {dialog === "off" && (
        <Dialog
          open
          onOpenChange={(o) => !o && setDialog(null)}
          title={t("home.keep_off_title")}
          footer={
            <>
              <Button variant="ghost" onClick={() => setDialog(null)}>
                {t("vault.cancel")}
              </Button>
              <Button variant="destructive" onClick={() => void turnOff()}>
                {t("home.keep_off_confirm")}
              </Button>
            </>
          }
        >
          <p>{t("home.keep_off_body")}</p>
        </Dialog>
      )}
      {/* Kept without a password, the help must not say «encrypted». */}
      <p className="text-xs text-muted-foreground">{t(keep && (mode === "plain" || mode === "legacy") ? "home.keep_help_plain" : "home.keep_help")}</p>
      {keep && mode !== "off" && (
        <div className="flex flex-wrap items-center gap-3 text-xs">
          <span className="flex items-center gap-1.5">
            {mode === "encrypted" ? <Lock className="size-3.5 text-primary" /> : <LockOpen className="size-3.5 text-amber-600" />}
            {t(`vault.status_${mode}`)}
          </span>
          {mode === "encrypted" && status?.unlocked && (
            <Button variant="outline" size="sm" onClick={() => setDialog("change")}>
              <KeyRound /> {t("vault.change")}
            </Button>
          )}
          {mode === "encrypted" && status?.unlocked && (
            <Button variant="ghost" size="sm" onClick={() => setDialog("plain")}>
              <LockOpen /> {t("vault.remove")}
            </Button>
          )}
          {mode !== "encrypted" && (
            <Button variant="outline" size="sm" onClick={() => setDialog("setup")}>
              <Lock /> {mode === "needs_password" ? t("vault.create_password") : t("vault.set_password")}
            </Button>
          )}
        </div>
      )}
      {/* Mounted only while open: typed passwords do not linger in memory. */}
      {dialog === "setup" && (
        <SetupDialog
          open
          onClose={() => setDialog(null)}
          onDone={() => void done()}
          min={min}
          migrate={mode === "legacy" || mode === "plain" ? "plain" : undefined}
        />
      )}
      {dialog === "change" && <ChangeDialog open onClose={() => setDialog(null)} min={min} />}
      {dialog === "plain" && (
        <Dialog
          open
          onOpenChange={(o) => !o && setDialog(null)}
          title={t("vault.remove_title")}
          footer={
            <>
              <Button variant="ghost" onClick={() => setDialog(null)}>
                {t("vault.cancel")}
              </Button>
              <Button variant="outline" onClick={() => void removePassword()}>
                <LockOpen /> {t("vault.plain_confirm")}
              </Button>
            </>
          }
        >
          <div className="space-y-2">
            <p>{t("vault.remove_body")}</p>
            <p className="text-xs">{t("vault.plain_warning")}</p>
          </div>
        </Dialog>
      )}
    </>
  );
}

/**
 * Before the program shows anything, an encrypted saved analysis asks for its password (or to
 * be forgotten): the results are restored only once it is open. An analysis kept in plain text
 * by an earlier version is offered to be encrypted.
 */
export function VaultGate({ children }: { children: React.ReactNode }) {
  const [status, setStatus] = React.useState<VaultStatus | null>(null);
  const [ready, setReady] = React.useState(false);
  const [migrateOpen, setMigrateOpen] = React.useState(true);
  React.useEffect(() => {
    void (async () => {
      try {
        const [s, settings] = await Promise.all([vaultApi.status(), api.getSettings()]);
        const lng = settings.language || systemLanguage();
        if (i18n.language !== lng) await i18n.changeLanguage(lng);
        setStatus(s);
        setReady(!(s.keep && s.file === "encrypted" && !s.unlocked));
      } catch {
        setReady(true);
      }
    })();
  }, []);
  if (!ready) return status ? <UnlockScreen onOpen={() => setReady(true)} /> : null;
  const legacy = !!status && vaultMode(status) === "legacy";
  return (
    <>
      {children}
      {legacy && status && migrateOpen && (
        <SetupDialog
          open
          onClose={() => setMigrateOpen(false)}
          onDone={() => {
            setMigrateOpen(false);
            setStatus(null);
          }}
          min={status.min_password}
          migrate="legacy"
        />
      )}
    </>
  );
}

function UnlockScreen({ onOpen }: { onOpen: () => void }) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const [password, setPassword] = React.useState("");
  const [confirmForget, setConfirmForget] = React.useState(false);
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const run = async (f: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await f();
      vaultChanged();
      onOpen();
    } catch (e) {
      setError(errorText(e));
      setBusy(false);
    }
  };
  const unlock = () => password && !busy && void run(() => vaultApi.unlock(password));
  return (
    <div className="h-screen bg-background">
      <Dialog
        open
        dismissable={false}
        title={confirmForget ? t("vault.forget") : t("vault.unlock_title")}
        footer={
          confirmForget ? (
            <>
              <Button variant="ghost" disabled={busy} onClick={() => setConfirmForget(false)}>
                {t("vault.back")}
              </Button>
              <Button variant="destructive" disabled={busy} onClick={() => void run(vaultApi.forget)}>
                {t("vault.forget_yes")}
              </Button>
            </>
          ) : (
            <>
              <Button variant="ghost" disabled={busy} onClick={() => setConfirmForget(true)}>
                {t("vault.forget")}
              </Button>
              <Button disabled={!password || busy} onClick={unlock}>
                {busy ? <Loader2 className="animate-spin" /> : <LockOpen />}
                {busy ? t("vault.unlocking") : t("vault.unlock")}
              </Button>
            </>
          )
        }
      >
        {confirmForget ? (
          <p>{t("vault.forget_confirm")}</p>
        ) : (
          <form
            className="space-y-4"
            onSubmit={(e) => {
              e.preventDefault();
              unlock();
            }}
          >
            <p>{t("vault.unlock_intro")}</p>
            <label className="block space-y-1">
              <span className="text-xs font-medium">{t("vault.password")}</span>
              <Input type="password" autoComplete="current-password" value={password} onChange={(e) => setPassword(e.target.value)} autoFocus />
            </label>
            {error && <p className="text-destructive">{error}</p>}
            <p className="text-xs text-muted-foreground">{t("vault.unlock_forgot")}</p>
            <button type="submit" hidden />
          </form>
        )}
      </Dialog>
    </div>
  );
}
