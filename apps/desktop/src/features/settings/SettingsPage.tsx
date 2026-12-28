import { useEffect, useState } from "react";
import { api } from "@/shared/api/client";
import { useSettings, useSettingsMutation } from "@/shared/api/queries";
import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { applyTheme, normalizeTheme, THEMES } from "@/shared/lib/theme";
import { cn } from "@/shared/lib/utils";

export function SettingsPage() {
  const settings = useSettings();
  const mutation = useSettingsMutation();
  const [vaultPath, setVaultPath] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const value = vaultPath ?? settings.data?.vaultPath ?? "";
  const theme = normalizeTheme(settings.data?.theme);
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    void api
      .appVersion()
      .then(setVersion)
      .catch(() => setVersion(null));
  }, []);

  return (
    <div className="flex h-full flex-col">
      <header className="border-border border-b px-5 py-3">
        <h1 className="text-[18px] font-semibold">Settings</h1>
        <p className="text-muted text-xs">
          The vault is a folder of Markdown files you can open in any editor.
        </p>
        <p className="text-muted mt-1 text-xs">Version {version ?? "unknown"}</p>
      </header>
      <form
        className="max-w-xl space-y-4 overflow-auto p-5"
        onSubmit={(event) => {
          event.preventDefault();
          setError(null);
          void mutation
            .mutateAsync({ vaultPath: value })
            .catch((err: unknown) => setError(err instanceof Error ? err.message : String(err)));
        }}
      >
        <div className="space-y-2">
          <Label>Theme</Label>
          <div className="flex flex-wrap gap-2">
            {THEMES.map((item) => (
              <button
                key={item.id}
                type="button"
                onClick={() => {
                  applyTheme(item.id);
                  void mutation.mutateAsync({ theme: item.id, accentColor: item.accent });
                }}
                className={cn(
                  "border-border bg-card flex items-center gap-2 rounded-[10px] border px-3 py-2 text-sm",
                  theme === item.id && "border-accent ring-accent/50 ring-1",
                )}
              >
                <span className="h-3.5 w-3.5 rounded-full" style={{ background: item.accent }} />
                {item.label}
              </button>
            ))}
          </div>
        </div>
        <div className="space-y-1">
          <Label htmlFor="vault-path">Vault location</Label>
          <Input
            id="vault-path"
            value={value}
            onChange={(event) => setVaultPath(event.target.value)}
          />
          <p className="text-muted text-xs">Default is ~/Documents/TaskTracker.</p>
        </div>
        <label className="flex items-center gap-2 text-sm">
          <Checkbox
            checked={settings.data?.notificationsEnabled ?? true}
            onCheckedChange={(checked) =>
              void mutation.mutateAsync({ notificationsEnabled: checked === true })
            }
          />
          Desktop notifications
        </label>
        <label className="flex items-center gap-2 text-sm">
          <Checkbox
            checked={settings.data?.waybarNerdFont ?? true}
            onCheckedChange={(checked) =>
              void mutation.mutateAsync({ waybarNerdFont: checked === true })
            }
          />
          Waybar Nerd Font glyphs
        </label>
        {error ? <p className="text-danger text-xs">{error}</p> : null}
        <Button type="submit" disabled={mutation.isPending}>
          Save vault location
        </Button>
      </form>
    </div>
  );
}
