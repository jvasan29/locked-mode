import { AlertTriangle, LockKeyhole, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import type { BlockProfile } from "../types";
import { localDateTime } from "../lib/domain";

export function ConfirmSession({ profile, endsAt, onCancel, onConfirm }: { profile: BlockProfile; endsAt: string; onCancel: () => void; onConfirm: () => Promise<void> }) {
  const [accepted, setAccepted] = useState(false);
  const [busy, setBusy] = useState(false);
  const closeRef = useRef<HTMLButtonElement>(null);
  useEffect(() => { closeRef.current?.focus(); const handler = (e: KeyboardEvent) => e.key === "Escape" && onCancel(); document.addEventListener("keydown", handler); return () => document.removeEventListener("keydown", handler); }, [onCancel]);
  return <div className="modal-backdrop" role="presentation">
    <section className="modal" role="dialog" aria-modal="true" aria-labelledby="confirm-title">
      <button ref={closeRef} className="icon-button modal-close" onClick={onCancel} aria-label="Close confirmation"><X size={20}/></button>
      <div className="modal-icon warning"><AlertTriangle size={24}/></div>
      <p className="eyebrow">Final review</p>
      <h2 id="confirm-title">This lock cannot be stopped early</h2>
      <p className="muted">Selected apps close immediately. Save your work before continuing.</p>
      <div className="review-grid">
        <div><span>Block list</span><strong>{profile.name}</strong></div>
        <div><span>Ends</span><strong>{localDateTime(endsAt)}</strong></div>
        <div><span>Applications</span><strong>{profile.targets.apps.length}</strong></div>
        <div><span>Websites</span><strong>{profile.targets.sites.length}</strong></div>
      </div>
      <label className="confirm-check"><input type="checkbox" checked={accepted} onChange={(event) => setAccepted(event.target.checked)} /><span>I understand that this strict session cannot be paused, shortened, or stopped.</span></label>
      <div className="modal-actions">
        <button className="button secondary" onClick={onCancel}>Go back</button>
        <button className="button danger" disabled={!accepted || busy} onClick={async () => { setBusy(true); await onConfirm(); setBusy(false); }}><LockKeyhole size={18}/>{busy ? "Starting…" : "Start locked session"}</button>
      </div>
    </section>
  </div>;
}
