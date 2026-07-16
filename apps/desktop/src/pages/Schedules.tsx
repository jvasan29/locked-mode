import { CalendarClock, Clock3, Plus, Power, Trash2 } from "lucide-react";
import { useState } from "react";
import type { BlockProfile, Schedule } from "../types";

const days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

export function Schedules({ schedules, profiles, ownerSid, onSave, onDelete }: {
  schedules: Schedule[];
  profiles: BlockProfile[];
  ownerSid: string;
  onSave: (schedule: Schedule) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
}) {
  const [editing, setEditing] = useState(false);
  const [mode, setMode] = useState<"weekly" | "oneOff">("weekly");
  const [name, setName] = useState("Deep work");
  const [profileId, setProfileId] = useState(profiles[0]?.id ?? "");
  const [selectedDays, setDays] = useState(["Mon", "Tue", "Wed", "Thu", "Fri"]);
  const [time, setTime] = useState("09:00");
  const [startsAt, setStartsAt] = useState(defaultStart());
  const [duration, setDuration] = useState(60);

  const save = async () => {
    const now = new Date().toISOString();
    const kind: Schedule["kind"] = mode === "weekly"
      ? { weekly: { days: selectedDays, localStart: `${time}:00`, windowsTimezone: Intl.DateTimeFormat().resolvedOptions().timeZone } }
      : { oneOff: { startsAt: new Date(startsAt).toISOString() } };
    await onSave({ id: crypto.randomUUID(), ownerSid, profileId, name, kind, durationMinutes: duration, enabled: true, createdAt: now, updatedAt: now });
    setEditing(false);
  };

  const valid = Boolean(name.trim() && profileId && (mode === "oneOff" ? new Date(startsAt).getTime() > Date.now() : selectedDays.length));
  return <>
    <header className="page-header"><div><p className="eyebrow">Automatic focus</p><h1>Schedules</h1><p>Build routines that start even when the app is closed.</p></div><button className="button primary" disabled={!profiles.length} onClick={() => setEditing(true)}><Plus size={18}/>New schedule</button></header>
    {!profiles.length && <div className="notice warning"><CalendarClock size={20}/><div><strong>Create a block list first</strong><p>A schedule needs a saved set of apps or sites.</p></div></div>}
    {editing && <section className="panel schedule-form">
      <div className="panel-heading"><div><p className="eyebrow">Plan protected time</p><h2>New schedule</h2></div><div className="segmented" aria-label="Schedule type"><button className={mode === "weekly" ? "selected" : ""} onClick={() => setMode("weekly")}>Weekly</button><button className={mode === "oneOff" ? "selected" : ""} onClick={() => setMode("oneOff")}>One-off</button></div></div>
      <div className="form-grid">
        <label><span>Name</span><input value={name} onChange={(event) => setName(event.target.value)}/></label>
        <label><span>Block list</span><select value={profileId} onChange={(event) => setProfileId(event.target.value)}>{profiles.map((profile) => <option key={profile.id} value={profile.id}>{profile.name}</option>)}</select></label>
        {mode === "weekly" ? <label><span>Start time</span><input type="time" value={time} onChange={(event) => setTime(event.target.value)}/></label> : <label><span>Starts</span><input type="datetime-local" value={startsAt} min={localInput(new Date())} onChange={(event) => setStartsAt(event.target.value)}/></label>}
        <label><span>Duration</span><select value={duration} onChange={(event) => setDuration(Number(event.target.value))}><option value={25}>25 minutes</option><option value={60}>1 hour</option><option value={120}>2 hours</option><option value={240}>4 hours</option><option value={480}>8 hours</option><option value={1440}>24 hours</option></select></label>
      </div>
      {mode === "weekly" && <fieldset><legend>Repeat on</legend><div className="day-picker">{days.map((day) => <button type="button" key={day} className={selectedDays.includes(day) ? "selected" : ""} aria-pressed={selectedDays.includes(day)} onClick={() => setDays((current) => current.includes(day) ? current.filter((item) => item !== day) : [...current, day])}>{day.slice(0, 1)}</button>)}</div></fieldset>}
      <div className="editor-actions"><p>Future schedules can be edited until they activate.</p><button className="button secondary" onClick={() => setEditing(false)}>Cancel</button><button className="button primary" disabled={!valid} onClick={save}>Save schedule</button></div>
    </section>}
    <div className="schedule-list">{schedules.map((schedule) => {
      const weeklyKind = "weekly" in schedule.kind ? schedule.kind.weekly : null;
      const oneOffKind = "oneOff" in schedule.kind ? schedule.kind.oneOff : null;
      return <article className="panel schedule-card" key={schedule.id}><span className="schedule-icon"><Clock3 size={21}/></span><div className="schedule-main"><div><h2>{schedule.name}</h2><p>{schedule.durationMinutes} minutes · {weeklyKind ? "Repeats weekly" : `Once on ${new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" }).format(new Date(oneOffKind!.startsAt))}`}</p></div><div className="schedule-days">{weeklyKind ? weeklyKind.days.map((day: string) => <span key={day}>{day}</span>) : <span>Once</span>}</div></div><span className={`status-label ${schedule.enabled ? "enabled" : ""}`}><Power size={14}/>{schedule.enabled ? "Enabled" : "Paused"}</span><button className="icon-button" aria-label={`Delete ${schedule.name}`} onClick={() => onDelete(schedule.id)}><Trash2 size={18}/></button></article>;
    })}</div>
  </>;
}

function defaultStart() {
  const date = new Date(Date.now() + 60 * 60_000);
  date.setMinutes(0, 0, 0);
  return localInput(date);
}

function localInput(date: Date) {
  const offset = date.getTimezoneOffset() * 60_000;
  return new Date(date.getTime() - offset).toISOString().slice(0, 16);
}
