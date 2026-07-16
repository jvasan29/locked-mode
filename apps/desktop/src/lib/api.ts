import type { AppData, AppTarget, BlockProfile, Schedule, Session, SiteTarget } from "../types";

const OWNER = `user:${localStorage.getItem("locked-mode-owner") ?? "desktop"}`;
const STORAGE_KEY = "locked-mode.prototype.data.v1";

function seed(): AppData {
  return {
    status: { contractVersion: 1, serviceHealthy: true, activeSessions: [], extensions: [], warnings: [] },
    profiles: [], schedules: [], activity: [],
    browserDomains: [], apps: [
      app("Discord", "C:\\Users\\You\\AppData\\Local\\Discord\\Discord.exe"),
      app("Steam", "C:\\Program Files (x86)\\Steam\\steam.exe"),
      app("Spotify", "C:\\Users\\You\\AppData\\Roaming\\Spotify\\Spotify.exe"),
      app("Microsoft Edge", "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe"),
    ],
  };
}

function app(displayName: string, path: string): AppTarget {
  return { id: crypto.randomUUID(), displayName, executablePath: path, identity: { kind: "unsigned", canonicalPath: path, sha256: "prototype" } };
}

function read(): AppData {
  const saved = localStorage.getItem(STORAGE_KEY);
  if (!saved) return seed();
  const data = JSON.parse(saved) as AppData;
  data.browserDomains ??= [];
  data.status.activeSessions = data.status.activeSessions.filter((session) => new Date(session.endsAt).getTime() > Date.now());
  return data;
}
function write(data: AppData) { localStorage.setItem(STORAGE_KEY, JSON.stringify(data)); }

export function isNativeRuntime(): boolean {
  return "__TAURI_INTERNALS__" in window;
}

async function tauriInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(command, args);
}

export const api = {
  owner: OWNER,
  async load(): Promise<AppData> {
    if (isNativeRuntime()) return tauriInvoke<AppData>("load_app_data", { ownerSid: OWNER });
    const data = read();
    data.status.serviceHealthy = false;
    data.status.warnings = ["Preview mode cannot block real applications. Open the native Windows app and install the enforcement service."];
    return data;
  },
  async saveProfile(profile: BlockProfile): Promise<void> {
    if (isNativeRuntime()) { await tauriInvoke<void>("save_profile", { ownerSid: OWNER, profile }); return; }
    const data = read(); data.profiles = [profile, ...data.profiles.filter((item) => item.id !== profile.id)]; write(data);
  },
  async startSession(session: Session): Promise<void> {
    if (isNativeRuntime()) { await tauriInvoke<void>("start_session", { session }); return; }
    throw new Error("Preview mode cannot start real blocking sessions. Open the native Windows app.");
  },
  async saveSchedule(schedule: Schedule): Promise<void> {
    if (isNativeRuntime()) { await tauriInvoke<void>("save_schedule", { schedule }); return; }
    const data = read(); data.schedules = [schedule, ...data.schedules.filter((item) => item.id !== schedule.id)]; write(data);
  },
  async deleteSchedule(scheduleId: string): Promise<void> {
    if (isNativeRuntime()) { await tauriInvoke<void>("delete_schedule", { ownerSid: OWNER, scheduleId }); return; }
    const data = read(); data.schedules = data.schedules.filter((item) => item.id !== scheduleId); write(data);
  },
  async discoverApps(): Promise<AppTarget[]> {
    return isNativeRuntime() ? tauriInvoke<AppTarget[]>("discover_apps") : read().apps;
  },
  async installEngine(): Promise<void> {
    if (!isNativeRuntime()) throw new Error("Open the native Windows app to install the enforcement engine.");
    await tauriInvoke<void>("install_engine");
  },
  async addSite(profileId: string, site: SiteTarget): Promise<void> {
    const data = read(); const profile = data.profiles.find((item) => item.id === profileId);
    if (profile) { profile.targets.sites.push(site); profile.updatedAt = new Date().toISOString(); write(data); }
  },
};
