export type AppIdentity =
  | { kind: "package"; packageFamilyName: string }
  | { kind: "signed"; publisherThumbprint: string; productName: string; originalFilename: string }
  | { kind: "unsigned"; canonicalPath: string; sha256: string };

export interface AppTarget {
  id: string;
  displayName: string;
  identity: AppIdentity;
  executablePath?: string;
  iconDataUrl?: string;
}

export interface SiteTarget {
  id: string;
  hostname: string;
  includeSubdomains: true;
  label?: string;
}

export interface TargetSnapshot { apps: AppTarget[]; sites: SiteTarget[] }
export interface BlockProfile {
  id: string; name: string; targets: TargetSnapshot; createdAt: string; updatedAt: string;
}
export interface Session {
  id: string; ownerSid: string; name: string; targets: TargetSnapshot;
  startsAt: string; endsAt: string; source: "timer" | "oneOffSchedule" | "recurringSchedule";
  scheduleId?: string;
  state: "pending" | "active" | "completed" | "failedOpen" | "missed";
  strict: true; createdAt: string;
}
export interface Schedule {
  id: string; ownerSid: string; profileId: string; name: string;
  kind: { oneOff: { startsAt: string } } | { weekly: { days: string[]; localStart: string; windowsTimezone: string } };
  durationMinutes: number; enabled: boolean; createdAt: string; updatedAt: string;
}
export interface ActivityEvent { id: string; ownerSid: string; targetId?: string; eventType: string; occurredAt: string }
export interface EngineStatus {
  contractVersion: number; serviceHealthy: boolean; activeSessions: Session[];
  nextSchedule?: Schedule; extensions: Array<{ browser: string; profile: string; connected: boolean; privateAccess: boolean; lastSeen?: string }>;
  warnings: string[];
}
export interface AppData {
  status: EngineStatus; profiles: BlockProfile[]; schedules: Schedule[]; activity: ActivityEvent[]; apps: AppTarget[]; browserDomains: string[];
}
