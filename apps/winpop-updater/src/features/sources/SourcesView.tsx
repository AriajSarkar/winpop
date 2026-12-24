import { memo, useCallback, useState } from "react";
import SelectMenu, { type SelectOption } from "@/components/SelectMenu";
import { isValidGithubRepo } from "@/lib/format";
import type { AvailableSources, CustomSource } from "@/types/updates";

const PACKAGE_FORMAT_OPTIONS: readonly SelectOption<"deb" | "appimage">[] = [
  { value: "deb", label: ".deb package" },
  { value: "appimage", label: ".AppImage" },
];

interface SourcesViewProps {
  sources: AvailableSources | null;
  customSources: CustomSource[];
  onAddCustom: (source: CustomSource) => Promise<void>;
  onRemoveCustom: (id: string) => Promise<void>;
}

export default memo(function SourcesView({
  sources,
  customSources,
  onAddCustom,
  onRemoveCustom,
}: SourcesViewProps) {
  const [name, setName] = useState("");
  const [repo, setRepo] = useState("");
  const [kind, setKind] = useState<"deb" | "appimage">("deb");
  const [pattern, setPattern] = useState(".deb");
  const [submitting, setSubmitting] = useState(false);
  const [removingId, setRemovingId] = useState<string | null>(null);
  const [formError, setFormError] = useState<string | null>(null);

  const handleKindChange = useCallback((next: "deb" | "appimage") => {
    setKind(next);
    setPattern(next === "deb" ? ".deb" : ".AppImage");
  }, []);

  const detectors = [
    {
      label: "APT (OS, Drivers, Apps)",
      detail: "System packages, VS Code, browsers, and kernel updates",
      ok: sources?.apt ?? null,
      icon: "ri-ubuntu-line",
    },
    {
      label: "Flatpak",
      detail: "User and system sandboxed desktop applications",
      ok: sources?.flatpak ?? null,
      icon: "ri-apps-2-line",
    },
    {
      label: "Firmware (LVFS / fwupd)",
      detail: "Device, dock, and BIOS/UEFI firmware updates",
      ok: sources?.fwupd ?? null,
      icon: "ri-shield-star-line",
    },
    {
      label: "Snap",
      detail: "Optional Snap packages if installed on this machine",
      ok: sources?.snap ?? null,
      icon: "ri-box-3-line",
    },
  ];

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setFormError(null);
    const trimmedName = name.trim();
    const trimmedRepo = repo.trim();
    const trimmedPattern = pattern.trim();

    if (!trimmedName) {
      setFormError("Enter an app name.");
      return;
    }
    if (!isValidGithubRepo(trimmedRepo)) {
      setFormError("Use the GitHub format owner/repo (for example: org/app).");
      return;
    }
    if (!trimmedPattern) {
      setFormError("Enter a release asset suffix (for example: .deb or .AppImage).");
      return;
    }

    const slug = `${trimmedName.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "app"}-${Date.now()}`;
    setSubmitting(true);
    try {
      await onAddCustom({
        id: slug,
        name: trimmedName,
        repo: trimmedRepo,
        assetPattern: trimmedPattern,
        kind,
        installedVersion: "0.0.0",
        installPath: null,
        sha256Asset: null,
      });
      setName("");
      setRepo("");
    } catch (err) {
      setFormError(String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleRemove = async (id: string) => {
    setFormError(null);
    setRemovingId(id);
    try {
      await onRemoveCustom(id);
    } catch (err) {
      setFormError(String(err));
    } finally {
      setRemovingId(null);
    }
  };

  return (
    <div className="wup-scroll wup-view-enter h-full overflow-y-auto px-5 py-4">
      <div className="space-y-4 pb-6">
        <div>
          <h1 className="text-[18px] font-semibold tracking-tight text-(--wup-ink)">Sources</h1>
          <p className="mt-0.5 text-[12.5px] text-(--wup-muted)">
            Package managers detected on this system and custom release sources.
          </p>
        </div>

        <section className="grid grid-cols-1 gap-2.5 sm:grid-cols-2" aria-label="Detected sources">
          {detectors.map((d) => (
            <div
              key={d.label}
              className="flex items-start justify-between gap-3 rounded-xl border border-(--wup-border) bg-(--wup-card) px-4 py-3"
            >
              <div className="flex min-w-0 items-start gap-3">
                <i aria-hidden="true" className={`${d.icon} mt-0.5 shrink-0 text-lg text-(--wup-accent)`} />
                <div className="min-w-0">
                  <div className="text-[13px] font-medium text-(--wup-ink)">{d.label}</div>
                  <div className="mt-0.5 text-[11.5px] text-(--wup-faint)">{d.detail}</div>
                </div>
              </div>
              <span
                className={`shrink-0 rounded-full px-2 py-0.5 text-[10.5px] font-medium ${
                  d.ok === null
                    ? "bg-(--wup-surface) text-(--wup-muted)"
                    : d.ok
                      ? "bg-(--wup-success-bg) text-(--wup-success-ink)"
                      : "bg-(--wup-surface) text-(--wup-faint)"
                }`}
              >
                {d.ok === null ? "Checking…" : d.ok ? "Active" : "Not installed"}
              </span>
            </div>
          ))}
        </section>

        <section className="rounded-xl border border-(--wup-border) bg-(--wup-card) p-4">
          <h2 className="text-[13.5px] font-semibold text-(--wup-ink)">Custom GitHub Releases</h2>
          <p className="mt-0.5 text-[12px] text-(--wup-muted)">
            Track standalone <code className="select-text">.deb</code> or{" "}
            <code className="select-text">.AppImage</code> releases outside APT or Flatpak. Stored in{" "}
            <code className="select-text">$XDG_CONFIG_HOME/winpop/updates-sources.toml</code>.
          </p>

          <form
            onSubmit={(e) => void handleSubmit(e)}
            className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-4"
          >
            <input
              type="text"
              aria-label="App name"
              placeholder="App name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              className="rounded-lg border border-(--wup-border) bg-(--wup-surface) px-3 py-1.5 text-[12.5px] text-(--wup-ink) placeholder:text-(--wup-faint)"
            />
            <input
              type="text"
              aria-label="GitHub repository (owner/repo)"
              placeholder="owner/repo"
              value={repo}
              onChange={(e) => setRepo(e.target.value)}
              className="rounded-lg border border-(--wup-border) bg-(--wup-surface) px-3 py-1.5 text-[12.5px] text-(--wup-ink) placeholder:text-(--wup-faint)"
            />
            <SelectMenu
              ariaLabel="Package format"
              value={kind}
              options={PACKAGE_FORMAT_OPTIONS}
              onChange={handleKindChange}
              size="md"
              fullWidth
            />
            <button
              type="submit"
              disabled={submitting}
              className={`rounded-lg border border-(--wup-accent-strong) bg-(--wup-accent-strong) px-3 py-1.5 text-[12.5px] font-medium text-(--wup-accent-fg) transition-opacity ${
                submitting ? "cursor-not-allowed opacity-60" : "cursor-pointer hover:opacity-90"
              }`}
            >
              {submitting ? "Adding…" : "Add source"}
            </button>
          </form>

          {formError && (
            <div
              role="alert"
              className="mt-2.5 flex items-center gap-1.5 text-[12px] text-(--wup-danger-ink) select-text"
            >
              <i aria-hidden="true" className="ri-error-warning-line shrink-0" />
              <span>{formError}</span>
            </div>
          )}

          <div className="mt-3 space-y-1.5">
            {customSources.length === 0 ? (
              <div className="rounded-lg border border-dashed border-(--wup-border) px-3 py-4 text-center text-[12px] text-(--wup-faint)">
                No custom GitHub sources added yet.
              </div>
            ) : (
              customSources.map((src) => (
                <div
                  key={src.id}
                  className="flex items-center justify-between gap-3 rounded-lg border border-(--wup-border-subtle) bg-(--wup-surface) px-3 py-2 text-[12.5px]"
                >
                  <div className="min-w-0 truncate select-text">
                    <span className="font-medium text-(--wup-ink)">{src.name}</span>{" "}
                    <span className="font-mono text-[11px] text-(--wup-muted)">{src.repo}</span>{" "}
                    <span className="text-[11px] text-(--wup-faint)">({src.kind})</span>
                  </div>
                  <button
                    type="button"
                    disabled={removingId === src.id}
                    aria-label={`Remove ${src.name}`}
                    onClick={() => void handleRemove(src.id)}
                    className="flex shrink-0 cursor-pointer items-center gap-1 rounded px-2 py-1 text-[11.5px] font-medium text-(--wup-danger-ink) transition-colors hover:bg-(--wup-danger-bg) disabled:cursor-not-allowed disabled:opacity-50"
                  >
                    <i aria-hidden="true" className="ri-delete-bin-6-line text-[12.5px]" />
                    <span>{removingId === src.id ? "Removing…" : "Remove"}</span>
                  </button>
                </div>
              ))
            )}
          </div>
        </section>
      </div>
    </div>
  );
});
