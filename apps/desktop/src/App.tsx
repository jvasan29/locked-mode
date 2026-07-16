import { useCallback, useEffect, useRef, useState } from "react";
import { Sidebar, type View } from "./components/Sidebar";
import { ConfirmSession } from "./components/ConfirmSession";
import { Onboarding } from "./components/Onboarding";
import { Dashboard } from "./pages/Dashboard";
import { BlockLists } from "./pages/BlockLists";
import { Schedules } from "./pages/Schedules";
import { ActivityPage } from "./pages/ActivityPage";
import { SettingsPage } from "./pages/SettingsPage";
import { api } from "./lib/api";
import type { AppData, BlockProfile, Schedule, Session } from "./types";

export default function App() {
  const [data, setData] = useState<AppData | null>(null);
  const [view, setView] = useState<View>("dashboard");
  const [onboarded, setOnboarded] = useState(localStorage.getItem("locked-mode-onboarded") === "true");
  const [theme, setTheme] = useState<"dark" | "light">((localStorage.getItem("locked-mode-theme") as "dark" | "light") || "dark");
  const [createProfile, setCreateProfile] = useState(false);
  const [pending, setPending] = useState<{ profile: BlockProfile; minutes: number } | null>(null);
  const [error, setError] = useState("");
  const refreshInFlight = useRef(false);
  const refresh = useCallback(async () => {
    if (refreshInFlight.current) return;
    refreshInFlight.current = true;
    try {
      setData(await api.load());
      setError("");
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : "The native engine could not be reached.");
    } finally {
      refreshInFlight.current = false;
    }
  }, []);
  useEffect(() => { void refresh(); const id = window.setInterval(refresh, 15_000); return () => clearInterval(id); }, [refresh]);
  useEffect(() => { document.documentElement.dataset.theme = theme; localStorage.setItem("locked-mode-theme", theme); }, [theme]);
  if (!onboarded) return <Onboarding onComplete={() => { localStorage.setItem("locked-mode-onboarded", "true"); setOnboarded(true); setView("blocks"); setCreateProfile(true); }}/>
  if (!data) return <div className="loading-screen" role="status"><span className="loading-mark"/>Loading your focus space…</div>;
  const saveProfile = async (profile: BlockProfile) => { await api.saveProfile(profile); setCreateProfile(false); await refresh(); };
  const start = async () => { if (!pending) return; const now = new Date(); const session: Session = { id: crypto.randomUUID(), ownerSid: api.owner, name: pending.profile.name, targets: structuredClone(pending.profile.targets), startsAt: now.toISOString(), endsAt: new Date(now.getTime() + pending.minutes * 60_000).toISOString(), source: "timer", state: "active", strict: true, createdAt: now.toISOString() }; try { await api.startSession(session); setPending(null); await refresh(); } catch (reason) { setError(reason instanceof Error ? reason.message : "The session could not start."); } };
  const saveSchedule = async (schedule: Schedule) => { await api.saveSchedule(schedule); await refresh(); };
  return <div className="app-shell"><Sidebar view={view} onChange={(next) => { setView(next); setCreateProfile(false); }}/><main id="main-content" className="main-content" tabIndex={-1}>
    {view === "dashboard" && <Dashboard data={data} onStart={(profile, minutes) => setPending({ profile, minutes })} onCreateProfile={() => { setView("blocks"); setCreateProfile(true); }} onNavigate={setView}/>}
    {view === "blocks" && <BlockLists profiles={data.profiles} apps={data.apps} browserDomains={data.browserDomains} onSave={saveProfile} initialCreate={createProfile}/>}
    {view === "schedules" && <Schedules schedules={data.schedules} profiles={data.profiles} ownerSid={api.owner} onSave={saveSchedule} onDelete={async (id) => { await api.deleteSchedule(id); await refresh(); }}/>}
    {view === "activity" && <ActivityPage activity={data.activity}/>}
    {view === "settings" && <SettingsPage theme={theme} engineHealthy={data.status.serviceHealthy} onTheme={setTheme} onInstallEngine={async () => { try { await api.installEngine(); [1500, 3500, 7000].forEach((delay) => window.setTimeout(() => void refresh(), delay)); } catch (reason) { setError(reason instanceof Error ? reason.message : "The engine could not be installed."); throw reason; } }}/>}
  </main>{pending && <ConfirmSession profile={pending.profile} endsAt={new Date(Date.now() + pending.minutes * 60_000).toISOString()} onCancel={() => setPending(null)} onConfirm={start}/>} {error && <div className="toast error" role="alert">{error}<button onClick={() => setError("")} aria-label="Dismiss error">×</button></div>}<div className="sr-only" aria-live="polite">{data.status.serviceHealthy ? "Enforcement engine ready" : "Enforcement engine unavailable"}</div></div>;
}
