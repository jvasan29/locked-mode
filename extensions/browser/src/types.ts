export interface SiteTarget { id: string; hostname: string; includeSubdomains: boolean; label?: string }
export interface Session { id: string; name: string; endsAt: string; targets: { sites: SiteTarget[] } }
export interface StoredState { sessions: Session[]; selectedDomains: string[]; lastSync?: string }
