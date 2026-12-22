import { useTranslation } from "react-i18next";
import { AlertTriangle, ShieldCheck } from "lucide-react";
import { cn } from "@/lib/utils";

/// The notice shown at first launch, in Settings and on every report (as approved by the jurist,
/// 21-dic-2026). `askProfessional`: with «IN CASE OF DOUBT…» in its place; the report leaves it
/// out because it already prints it above, under the title of the page.
export function NoticeText({ askProfessional = true }: { askProfessional?: boolean }) {
  const { t } = useTranslation();
  return (
    <div className="space-y-3">
      <p className="font-medium">{t("notice.not_diagnosis")}</p>
      <p>{t("notice.confirm")}</p>
      {askProfessional && <p className="font-bold">{t("notice.ask_professional")}</p>}
      <p>{t("notice.liability")}</p>
      <p>{t("notice.offline")}</p>
      <p>{t("notice.consent")}</p>
      <p>{t("notice.emotional")}</p>
    </div>
  );
}

/// A short banner for the top of result pages. `origins`: the pages about ancestry and the past,
/// where "it is not a diagnosis" says nothing; they get their own warning.
export function NoticeBanner({ className, origins = false }: { className?: string; origins?: boolean }) {
  const { t } = useTranslation();
  return (
    <div className={cn("flex items-start gap-3 rounded-lg border border-fair/50 bg-fair/10 p-3 text-sm", className)}>
      <AlertTriangle className="mt-0.5 size-4 shrink-0 text-fair" />
      <p>{t(origins ? "notice.banner_origins" : "notice.banner")}</p>
    </div>
  );
}

export function OfflineNote() {
  const { t } = useTranslation();
  return (
    <div className="flex items-start gap-2 text-xs text-muted-foreground">
      <ShieldCheck className="mt-0.5 size-3.5 shrink-0" />
      <span>{t("notice.offline_short")}</span>
    </div>
  );
}
