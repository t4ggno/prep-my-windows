import { useEffect, useState } from "react";
import { LoaderCircle } from "lucide-react";
import { ViewHeader } from "@/components/common";
import { Button } from "@/components/ui/button";
import { errorMessage } from "@/lib/utils";
import { offerPrice, planApi, planName, type PlanLink, type PlanState } from "@/plan";

const legalLinks: Array<[PlanLink, string]> = [
  ["terms", "Terms"],
  ["privacy", "Privacy"],
  ["eula", "EULA"],
  ["delete-account", "Delete account"],
  ["product", "Product"],
];

export function PlanView({
  plan,
  onChange,
}: {
  plan: PlanState | null;
  onChange: (plan: PlanState) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const free = plan?.plan === "free";

  useEffect(() => {
    void planApi
      .refresh()
      .then(onChange)
      .catch((failure: unknown) => console.error("Could not refresh the plan", failure));
  }, [onChange]);

  async function run(action: () => Promise<PlanState>) {
    setBusy(true);
    setError(null);
    try {
      onChange(await action());
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setBusy(false);
    }
  }

  function open(link: PlanLink) {
    void planApi.open(link).catch((caught: unknown) => setError(errorMessage(caught)));
  }

  return (
    <div className="view-stack settings-view">
      <ViewHeader title="Plan" />
      <section className="settings-card">
        <div className="section-label">{plan ? planName(plan.plan) : "Plan"}</div>
        {free &&
          plan.offers.map((offer) => (
            <div className="settings-row" key={offer.offerId}>
              <span>
                {planName(offer.plan)} · {offerPrice(offer)}
              </span>
              <Button onClick={() => void run(() => planApi.upgrade(offer.offerId))} disabled={busy}>
                Upgrade
              </Button>
            </div>
          ))}
        <div className="button-row">
          {plan && !free && (
            <Button variant="secondary" onClick={() => open("manage")}>
              Manage plan
            </Button>
          )}
          <Button variant="secondary" onClick={() => void run(planApi.restore)} disabled={busy}>
            {busy && <LoaderCircle className="size-4 animate-spin" />}
            Restore purchase
          </Button>
        </div>
        {error && (
          <div className="text-sm text-red-400" role="alert">
            {error}
          </div>
        )}
      </section>
      <nav className="button-row" aria-label="Legal">
        {legalLinks.map(([link, label]) => (
          <Button key={link} variant="ghost" size="sm" onClick={() => open(link)}>
            {label}
          </Button>
        ))}
      </nav>
    </div>
  );
}
