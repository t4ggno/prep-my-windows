import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";

export type Entitlement = "profiles.multiple" | "deploy.silent";

export interface Offer {
  offerId: string;
  plan: string;
  kind: "subscription" | "one_time";
  interval: "month" | "year" | null;
  price: { amountMinor: number; currency: string };
}

export interface PlanState {
  plan: string;
  entitlements: string[];
  offers: Offer[];
}

export type PlanLink = "manage" | "terms" | "privacy" | "eula" | "delete-account" | "product";

export interface SavedProfile {
  id: string;
  name: string;
}

export const planApi = {
  state: () => invoke<PlanState>("plan_state"),
  refresh: () => invoke<PlanState>("plan_refresh"),
  upgrade: (offerId: string) => invoke<PlanState>("plan_upgrade", { offerId }),
  restore: () => invoke<PlanState>("plan_restore"),
  open: (link: PlanLink) => invoke<void>("plan_open", { link }),
  listProfiles: () => invoke<SavedProfile[]>("list_profiles"),
  saveProfile: (name: string) => invoke<SavedProfile>("save_profile", { name }),
  switchProfile: (id: string) => invoke<void>("switch_profile", { id }),
  deleteProfile: (id: string) => invoke<void>("delete_profile", { id }),
  exportDeployProfile: (path: string) => invoke<void>("export_deploy_profile", { path }),
};

export function planName(plan: string): string {
  return plan.charAt(0).toUpperCase() + plan.slice(1);
}

export function offerPrice(offer: Offer): string {
  const amount = new Intl.NumberFormat(undefined, {
    style: "currency",
    currency: offer.price.currency,
  }).format(offer.price.amountMinor / 100);
  return offer.interval ? `${amount} / ${offer.interval}` : amount;
}

export function useSavedProfiles() {
  const [profiles, setProfiles] = useState<SavedProfile[]>([]);
  const reload = useCallback(
    () =>
      planApi
        .listProfiles()
        .then(setProfiles)
        .catch((failure: unknown) => console.error("Could not list profiles", failure)),
    [],
  );
  useEffect(() => {
    void reload();
  }, [reload]);
  return { profiles, reload };
}

export type SavedProfiles = ReturnType<typeof useSavedProfiles>;

export function usePlan() {
  const [plan, setPlan] = useState<PlanState | null>(null);
  useEffect(() => {
    const read = () =>
      void planApi
        .state()
        .then(setPlan)
        .catch((failure: unknown) => console.error("Could not read the plan", failure));
    read();
    window.addEventListener("focus", read);
    return () => window.removeEventListener("focus", read);
  }, []);
  const has = useCallback(
    (entitlement: Entitlement) => Boolean(plan?.entitlements.includes(entitlement)),
    [plan],
  );
  return { plan, has, setPlan };
}
