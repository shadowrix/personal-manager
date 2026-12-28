import { useState } from "react";
import { useSettings, useSettingsMutation } from "@/shared/api/queries";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";

export function SettingsPage() {
  const settings = useSettings();
  const mutation = useSettingsMutation();
  const [vaultPath, setVaultPath] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const value = vaultPath ?? settings.data?.vaultPath ?? "";

  return (
    <div className="flex h-full flex-col">
      <header className="border-border border-b px-5 py-3">
        <h1 className="text-[18px] font-semibold">Settings</h1>
        <p className="text-muted text-xs">
          The vault is a folder of Markdown files you can open in any editor.
        </p>
      </header>
      <form
        className="max-w-xl space-y-4 p-5"
        onSubmit={(event) => {
          event.preventDefault();
          setError(null);
          void mutation
            .mutateAsync({ vaultPath: value })
            .catch((err: unknown) => setError(err instanceof Error ? err.message : String(err)));
        }}
      >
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
          <input
            type="checkbox"
            checked={settings.data?.notificationsEnabled ?? true}
            onChange={(event) =>
              void mutation.mutateAsync({ notificationsEnabled: event.target.checked })
            }
          />
          Desktop notifications
        </label>
        <label className="flex items-center gap-2 text-sm">
          <input
            type="checkbox"
            checked={settings.data?.waybarNerdFont ?? true}
            onChange={(event) =>
              void mutation.mutateAsync({ waybarNerdFont: event.target.checked })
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
