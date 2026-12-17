// The language selector. The program starts in the language of the system (systemLanguage) and
// the person can change it here; the same control is on the first page, in the notice shown at
// the first start and in Settings (asked by the author, 16-dic).
import { useTranslation } from "react-i18next";
import { Languages } from "lucide-react";
import i18n, { available, systemLanguage } from "@/i18n";
import { api } from "@/lib/api";
import { cn } from "@/lib/utils";
import { useApp } from "@/state";
import { Select } from "@/components/ui";

export function LanguageSelect({ className, icon = false }: { className?: string; icon?: boolean }) {
  const { t } = useTranslation();
  const { settings, reloadSettings } = useApp();
  if (!settings) return null;
  return (
    <span className={cn("inline-flex items-center gap-2", className)}>
      {icon && <Languages className="size-4 text-muted-foreground" aria-hidden />}
      <Select
        aria-label={t("settings.language")}
        value={settings.language}
        onChange={async (e) => {
          await api.setLanguage(e.target.value);
          await reloadSettings();
          void i18n.changeLanguage(e.target.value || systemLanguage());
        }}
      >
        <option value="">{t("settings.system_language")}</option>
        {available.map((l) => (
          <option key={l.code} value={l.code} lang={l.code}>
            {l.name}
          </option>
        ))}
      </Select>
    </span>
  );
}
