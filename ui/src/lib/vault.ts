// The saved analysis, encrypted with the person's password (src-tauri/src/vault.rs).
import * as React from "react";
import { invoke } from "@tauri-apps/api/core";

export interface VaultStatus {
  /** The analysis is kept on this computer. */
  keep: boolean;
  /** What there is on disk. */
  file: "none" | "plain" | "encrypted";
  /** The password was given in this session. */
  unlocked: boolean;
  /** The person chose to keep it without a password. */
  plain_chosen: boolean;
  min_password: number;
}

const CHANGED = "odna-vault-changed";

/** Tell every view showing the state of the saved analysis to look again. */
export function vaultChanged() {
  window.dispatchEvent(new Event(CHANGED));
}

export const vaultApi = {
  status: () => invoke<VaultStatus>("vault_status"),
  unlock: (password: string) => invoke<void>("vault_unlock", { password }),
  /** With `null`, kept without a password (only when the person chooses it). */
  enable: (password: string | null) => invoke<void>("vault_enable", { password }),
  changePassword: (current: string, next: string) => invoke<void>("vault_change_password", { current, new: next }),
  forget: () => invoke<void>("vault_forget"),
};

/** Kept with a password, nothing to ask; or what is missing. */
export function vaultMode(s: VaultStatus): "off" | "encrypted" | "plain" | "legacy" | "needs_password" {
  if (!s.keep) return "off";
  if (s.unlocked || s.file === "encrypted") return "encrypted";
  if (s.plain_chosen) return "plain";
  if (s.file === "plain") return "legacy";
  return "needs_password";
}

export function useVaultStatus(): [VaultStatus | null, () => void] {
  const [status, setStatus] = React.useState<VaultStatus | null>(null);
  const refresh = React.useCallback(() => {
    void vaultApi.status().then(setStatus, () => {});
  }, []);
  React.useEffect(() => {
    refresh();
    window.addEventListener(CHANGED, refresh);
    return () => window.removeEventListener(CHANGED, refresh);
  }, [refresh]);
  return [status, refresh];
}
