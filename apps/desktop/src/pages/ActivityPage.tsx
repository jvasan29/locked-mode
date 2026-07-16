import { Activity, CalendarCheck, ShieldX } from "lucide-react";
import type { ActivityEvent } from "../types";
import { localDateTime } from "../lib/domain";

export function ActivityPage({ activity }: { activity: ActivityEvent[] }) {
  return <><header className="page-header"><div><p className="eyebrow">Stored for 30 days</p><h1>Activity</h1><p>Minimal local events—never browsing history or page titles.</p></div></header><section className="panel"><div className="activity-list">{activity.length ? activity.map((event) => <div className="activity-row" key={event.id}><span className="activity-icon">{event.eventType.includes("blocked") ? <ShieldX size={19}/> : <CalendarCheck size={19}/>}</span><div><strong>{label(event.eventType)}</strong><p>{localDateTime(event.occurredAt)}</p></div></div>) : <div className="large-empty"><Activity size={30}/><h2>Nothing recorded yet</h2><p>Session starts and blocks will appear here.</p></div>}</div></section></>;
}
function label(type: string) { return ({ "session.started": "Strict session started", "session.completed": "Session completed", "app.blocked": "Application launch blocked", "site.blocked": "Website blocked" } as Record<string,string>)[type] ?? type; }
