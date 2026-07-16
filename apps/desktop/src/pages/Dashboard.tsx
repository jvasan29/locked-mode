import { ArrowRight, CalendarClock, CheckCircle2, Clock3, LockKeyhole, Plus, ShieldCheck } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import type { AppData, BlockProfile, Session } from "../types";
import { formatRemaining, localDateTime } from "../lib/domain";

export function Dashboard({ data, onStart, onCreateProfile, onNavigate }: { data: AppData; onStart: (profile: BlockProfile, minutes: number) => void; onCreateProfile: () => void; onNavigate: (view: "blocks" | "schedules") => void }) {
  const [minutes, setMinutes] = useState(25);
  const [profileId, setProfileId] = useState(data.profiles[0]?.id ?? "");
  const active = data.status.activeSessions[0];
  useEffect(() => { if (!profileId && data.profiles[0]) setProfileId(data.profiles[0].id); }, [data.profiles, profileId]);
  const profile = useMemo(() => data.profiles.find((item) => item.id === profileId), [data.profiles, profileId]);
  return <>
    <header className="page-header"><div><p className="eyebrow">Your focus space</p><h1>Dashboard</h1><p>Everything you need to start and stay focused.</p></div><span className={`health-pill ${data.status.serviceHealthy ? "healthy" : "error"}`}><span/>{data.status.serviceHealthy ? "Engine ready" : "Engine offline"}</span></header>
    {active ? <ActiveSession session={active} /> : <section className="focus-hero">
      <div className="focus-copy"><span className="hero-icon"><ShieldCheck size={28}/></span><div><p className="eyebrow">Ready when you are</p><h2>Start a focused session</h2><p>Choose a block list and a finish time. Once it starts, it stays locked.</p></div></div>
      {data.profiles.length ? <div className="quick-form">
        <label><span>Block list</span><select value={profileId} onChange={(e) => setProfileId(e.target.value)}>{data.profiles.map((item) => <option key={item.id} value={item.id}>{item.name}</option>)}</select></label>
        <label><span>Duration</span><select value={minutes} onChange={(e) => setMinutes(Number(e.target.value))}><option value={15}>15 minutes</option><option value={25}>25 minutes</option><option value={45}>45 minutes</option><option value={60}>1 hour</option><option value={120}>2 hours</option></select></label>
        <button className="button primary" disabled={!profile || !data.status.serviceHealthy} onClick={() => profile && onStart(profile, minutes)}><LockKeyhole size={18}/>{data.status.serviceHealthy ? "Review session" : "Engine required"}</button>
      </div> : <button className="button primary" onClick={onCreateProfile}><Plus size={18}/>Create a block list</button>}
    </section>}
    {!data.status.serviceHealthy && <div className="notice danger"><LockKeyhole size={20}/><div><strong>Real blocking is not active</strong><p>{data.status.warnings[0] ?? "Install and start the Windows enforcement service before beginning a strict session."}</p></div></div>}
    <div className="stats-grid">
      <article className="stat-card"><span className="stat-icon blue"><Clock3 size={20}/></span><div><span>Focused today</span><strong>{active ? "In progress" : "0 min"}</strong></div></article>
      <article className="stat-card"><span className="stat-icon green"><CheckCircle2 size={20}/></span><div><span>Sessions completed</span><strong>{data.activity.filter((e) => e.eventType === "session.completed").length}</strong></div></article>
      <article className="stat-card"><span className="stat-icon amber"><CalendarClock size={20}/></span><div><span>Next routine</span><strong>{data.schedules[0]?.name ?? "None yet"}</strong></div></article>
    </div>
    <div className="content-grid">
      <section className="panel"><div className="panel-heading"><div><p className="eyebrow">Saved sets</p><h2>Block lists</h2></div><button className="text-button" onClick={() => onNavigate("blocks")}>Manage <ArrowRight size={16}/></button></div>
        {data.profiles.length ? <div className="compact-list">{data.profiles.slice(0, 3).map((item) => <div className="compact-row" key={item.id}><span className="list-avatar"><LockKeyhole size={18}/></span><div><strong>{item.name}</strong><p>{item.targets.apps.length} apps · {item.targets.sites.length} sites</p></div></div>)}</div> : <Empty text="Your reusable block lists will appear here."/>}
      </section>
      <section className="panel"><div className="panel-heading"><div><p className="eyebrow">Coming up</p><h2>Schedules</h2></div><button className="text-button" onClick={() => onNavigate("schedules")}>View all <ArrowRight size={16}/></button></div>
        {data.schedules[0] ? <div className="next-schedule"><CalendarClock size={22}/><div><strong>{data.schedules[0].name}</strong><p>{data.schedules[0].durationMinutes} minutes · {data.schedules[0].enabled ? "Enabled" : "Paused"}</p></div></div> : <Empty text="Add a routine to make focus automatic."/>}
      </section>
    </div>
  </>;
}

function ActiveSession({ session }: { session: Session }) {
  const [, setTick] = useState(0); useEffect(() => { const id = window.setInterval(() => setTick((n) => n + 1), 1000); return () => clearInterval(id); }, []);
  return <section className="active-hero" aria-live="polite"><div className="pulse-lock"><LockKeyhole size={28}/></div><div><p className="eyebrow">Strict session active</p><h2>{session.name}</h2><p>Ends {localDateTime(session.endsAt)} · {session.targets.apps.length} apps and {session.targets.sites.length} sites blocked</p></div><strong className="countdown">{formatRemaining(session.endsAt)}</strong></section>;
}
function Empty({ text }: { text: string }) { return <p className="empty-copy">{text}</p> }
