import { useState } from "react";
import { Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import type { Mutate } from "@/hooks/useAppData";
import { planApi, type SavedProfiles } from "@/plan";

export function ProfileLibrary({
  library,
  unlocked,
  pending,
  mutate,
  onUpgrade,
}: {
  library: SavedProfiles;
  unlocked: boolean;
  pending: ReadonlySet<string>;
  mutate: Mutate;
  onUpgrade: () => void;
}) {
  const [name, setName] = useState("");
  const busy = pending.has("profile");

  async function save() {
    if (await mutate("profile", () => planApi.saveProfile(name))) {
      setName("");
      await library.reload();
    }
  }

  async function remove(id: string) {
    if (await mutate("profile", () => planApi.deleteProfile(id))) await library.reload();
  }

  return (
    <section className="settings-card">
      <div className="section-label">Saved profiles</div>
      {library.profiles.map((profile) => (
        <div className="settings-row" key={profile.id}>
          <span>{profile.name}</span>
          <div className="flex items-center gap-2">
            {unlocked ? (
              <Button
                variant="secondary"
                size="sm"
                onClick={() => void mutate("profile", () => planApi.switchProfile(profile.id))}
                disabled={busy}
              >
                Apply
              </Button>
            ) : (
              <Button size="sm" onClick={onUpgrade}>
                Upgrade
              </Button>
            )}
            <Button
              variant="ghost"
              size="sm"
              onClick={() => void remove(profile.id)}
              disabled={busy}
              aria-label={`Delete ${profile.name}`}
            >
              <Trash2 className="size-4" />
            </Button>
          </div>
        </div>
      ))}
      {unlocked ? (
        <form
          className="settings-row"
          onSubmit={(event) => {
            event.preventDefault();
            void save();
          }}
        >
          <Input
            aria-label="Profile name"
            placeholder="Profile name"
            maxLength={80}
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
          <Button type="submit" disabled={busy || name.trim() === ""}>
            Save current
          </Button>
        </form>
      ) : (
        <div className="settings-row">
          <span>Save current</span>
          <Button onClick={onUpgrade}>Upgrade</Button>
        </div>
      )}
    </section>
  );
}
