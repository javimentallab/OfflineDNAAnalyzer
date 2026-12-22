import * as React from "react";
import { useTranslation } from "react-i18next";
import { open } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { FolderOpen, Loader2 } from "lucide-react";
import { api, isUiError } from "@/lib/api";
import { useApp } from "@/state";
import { Button, Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui";
import { NoticeText } from "@/components/Notice";
import { LanguageSelect } from "@/components/LanguageSelect";

export default function SettingsPage() {
  const { t } = useTranslation();
  const { settings, reloadSettings, reloadBases, setPage } = useApp();
  const [moving, setMoving] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  if (!settings) return null;

  const changeDir = async (path: string) => {
    setMoving(true);
    setError(null);
    try {
      await api.setDataDir(path);
      await reloadSettings();
      await reloadBases();
    } catch (e) {
      setError(isUiError(e) ? t(`error.${e.code}`, { defaultValue: e.detail }) : String(e));
    } finally {
      setMoving(false);
    }
  };

  return (
    <div className="mx-auto max-w-3xl space-y-6 p-8">
      <h1 className="text-2xl font-semibold">{t("settings.title")}</h1>
      <Card>
        <CardHeader>
          <CardTitle>{t("settings.language")}</CardTitle>
        </CardHeader>
        <CardContent>
          <LanguageSelect />
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>{t("settings.data_dir")}</CardTitle>
          <CardDescription>{t("settings.data_dir_desc")}</CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <code className="block break-all rounded bg-muted px-2 py-1 text-xs">{settings.data_dir}</code>
          <div className="flex flex-wrap gap-2">
            <Button
              variant="outline"
              size="sm"
              disabled={moving}
              onClick={async () => {
                const p = await open({ directory: true, multiple: false });
                if (typeof p === "string") await changeDir(p);
              }}
            >
              {moving ? <Loader2 className="animate-spin" /> : <FolderOpen />} {t("settings.change")}
            </Button>
            {settings.data_dir !== settings.default_data_dir && (
              <Button variant="ghost" size="sm" disabled={moving} onClick={() => void changeDir("")}>
                {t("settings.reset_dir")}
              </Button>
            )}
            <Button variant="ghost" size="sm" onClick={() => void revealItemInDir(settings.data_dir).catch((e) => setError(String(e)))}>
              {t("settings.show_folder")}
            </Button>
          </div>
          {error && <p className="text-sm text-destructive">{error}</p>}
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>{t("settings.network")}</CardTitle>
          <CardDescription>{t("settings.network_desc")}</CardDescription>
        </CardHeader>
        <CardContent>
          {/* Nothing is looked for or downloaded on its own (decided by the author, 25-nov). */}
          <p className="text-sm text-muted-foreground">{t("settings.check_manual")}</p>
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>{t("notice.title")}</CardTitle>
        </CardHeader>
        <CardContent className="text-sm">
          <NoticeText />
        </CardContent>
      </Card>
      <p className="text-xs text-muted-foreground">
        OfflineDNAAnalyzer {settings.version} · {t("settings.licence")} ·{" "}
        <button className="underline underline-offset-2 hover:text-foreground" onClick={() => setPage("credits")}>
          {t("credits.title")}
        </button>{" "}
        ·{" "}
        <button className="underline underline-offset-2 hover:text-foreground" onClick={() => setPage("terms")}>
          {t("legal.terms")}
        </button>{" "}
        ·{" "}
        <button className="underline underline-offset-2 hover:text-foreground" onClick={() => setPage("privacy")}>
          {t("legal.privacy")}
        </button>
      </p>
    </div>
  );
}
