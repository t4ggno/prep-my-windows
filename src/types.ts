export type Section =
  | "overview"
  | "policy"
  | "software"
  | "apps"
  | "autostart"
  | "processes"
  | "network"
  | "activity"
  | "plan"
  | "settings";

export type CatalogSection =
  | "policies"
  | "packages"
  | "networkBlocks"
  | "scheduledTasks";

export interface EngineStatus {
  busy: boolean;
  lastEnforcedAt: string | null;
  reappliedTotal: number;
  killedTotal: number;
}

export interface SystemInfo {
  productName: string;
  displayVersion: string;
  buildNumber: string;
  isWindows11: boolean;
  isElevated: boolean;
}

export interface PolicyChoice {
  id: string;
  label: string;
  value: string;
}

export type ValueEditor = "choice" | "activeHoursStart" | "activeHoursEnd";

export interface RegistryLocation {
  key: string;
  value: string;
}

export interface PolicyItem {
  id: string;
  name: string;
  category: string;
  scope: string;
  enabled: boolean;
  compliant: boolean;
  current: string;
  wanted: string;
  choices: PolicyChoice[];
  choice: string | null;
  editor: ValueEditor;
  recommended: string;
  recommendedEnabled: boolean;
  registry: RegistryLocation | null;
  available: boolean;
  unavailableReason: string | null;
  software: string | null;
}

export interface PackageItem {
  id: string;
  name: string;
  packageName: string;
  enabled: boolean;
  installed: boolean;
  provisioned: boolean;
  removable: boolean;
}

export interface InstalledPackage {
  name: string;
  fullName: string;
  publisher: string;
  version: string;
  provisioned: boolean;
  removable: boolean;
}

export interface NetworkItem {
  id: string;
  domain: string;
  enabled: boolean;
  blocked: boolean;
}

export type TaskStatus = "enabled" | "disabled" | "missing" | "unknown";

export interface ScheduledTaskItem {
  id: string;
  name: string;
  path: string;
  enabled: boolean;
  status: TaskStatus;
  software: string | null;
}

export interface SoftwareItem {
  id: string;
  name: string;
  installed: boolean;
}

export interface ProcessRule {
  id: string;
  name: string;
  executableName: string;
  executablePath: string | null;
  enabled: boolean;
  builtIn: boolean;
}

export interface ProcessInfo {
  name: string;
  executablePath: string;
  instances: number;
}

export interface NewProcessRule {
  name: string;
  executableName: string;
  executablePath: string | null;
}

export type AutostartKind =
  | "registry"
  | "startupFolder"
  | "scheduledTask"
  | "service";

export interface AutostartEntry {
  id: string;
  name: string;
  command: string;
  kind: AutostartKind;
  source: string;
  location: string;
  state: string;
}

export interface AutostartRule {
  id: string;
  name: string;
  kind: AutostartKind;
  location: string;
}

export interface ActivityEvent {
  id: string;
  timestamp: string;
  kind: string;
  message: string;
  details: string[];
  success: boolean;
}

export type ChangeSection = "setting" | "app" | "network" | "scheduledTask" | "autostart";

export interface ReappliedChange {
  key: string;
  name: string;
  section: ChangeSection;
  reverts: number;
  lastRevertedAt: string;
  lastFound: string;
  wanted: string;
}

export interface AppSettings {
  enforcementEnabled: boolean;
  policies: Record<string, boolean>;
  policyChoices: Record<string, string>;
  packages: Record<string, boolean>;
  networkBlocks: Record<string, boolean>;
  scheduledTasks: Record<string, boolean>;
  processRules: ProcessRule[];
  mutedProcessNotifications: string[];
  customPackages: string[];
  blockedAutostarts: AutostartRule[];
  startWithWindows: boolean;
  activeHoursStart: number;
  activeHoursEnd: number;
}

export interface Snapshot {
  system: SystemInfo;
  status: EngineStatus;
  settings: AppSettings;
  policies: PolicyItem[];
  packages: PackageItem[];
  installedPackages: InstalledPackage[];
  networkBlocks: NetworkItem[];
  scheduledTasks: ScheduledTaskItem[];
  software: SoftwareItem[];
  activity: ActivityEvent[];
  reapplied: ReappliedChange[];
}

export interface LiveState {
  status: EngineStatus;
  activity: ActivityEvent[];
}

export interface ActiveHours {
  activeHoursStart: number;
  activeHoursEnd: number;
}

export interface RuntimeSettings extends ActiveHours {
  startWithWindows: boolean;
}
