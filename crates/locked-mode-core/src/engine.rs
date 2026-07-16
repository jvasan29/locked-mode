use crate::{
    validate_schedule, ActivityEvent, BlockProfile, EngineStatus, Schedule, Session, SessionState,
    Store, CONTRACT_VERSION, MAX_SESSION_MINUTES,
};
use chrono::{Datelike, Duration, LocalResult, TimeZone, Utc};
use chrono_tz::Tz;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("invalid hostname")]
    InvalidHostname,
    #[error("session duration must be between 1 minute and 24 hours")]
    InvalidDuration,
    #[error("session must be strict")]
    SessionMustBeStrict,
    #[error("session must include at least one target")]
    EmptyTargets,
    #[error(transparent)]
    Schedule(#[from] crate::ScheduleValidationError),
    #[error(transparent)]
    Store(#[from] rusqlite::Error),
}

pub struct Engine {
    store: Store,
}

impl Engine {
    pub fn new(store: Store) -> Self {
        Self { store }
    }

    pub fn save_profile(&self, owner_sid: &str, profile: &BlockProfile) -> Result<(), EngineError> {
        self.store.save_profile(owner_sid, profile)?;
        Ok(())
    }

    pub fn profiles(&self, owner_sid: &str) -> Result<Vec<BlockProfile>, EngineError> {
        Ok(self.store.profiles(owner_sid)?)
    }

    pub fn save_schedule(&self, schedule: &Schedule) -> Result<(), EngineError> {
        validate_schedule(schedule)?;
        self.store.save_schedule(schedule)?;
        Ok(())
    }

    pub fn delete_future_schedule(&self, owner_sid: &str, id: Uuid) -> Result<bool, EngineError> {
        Ok(self.store.delete_schedule(owner_sid, id)?)
    }

    pub fn schedules(&self, owner_sid: &str) -> Result<Vec<Schedule>, EngineError> {
        Ok(self.store.schedules(owner_sid)?)
    }

    pub fn start_session(&self, session: &Session) -> Result<(), EngineError> {
        if !session.strict {
            return Err(EngineError::SessionMustBeStrict);
        }
        if session.targets.apps.is_empty() && session.targets.sites.is_empty() {
            return Err(EngineError::EmptyTargets);
        }
        let minutes = (session.ends_at - session.starts_at).num_minutes();
        if minutes < 1 || minutes > i64::from(MAX_SESSION_MINUTES) {
            return Err(EngineError::InvalidDuration);
        }
        self.store.insert_session(session)?;
        self.store.record_activity(&ActivityEvent {
            id: Uuid::new_v4(),
            owner_sid: session.owner_sid.clone(),
            target_id: None,
            event_type: "session.started".into(),
            occurred_at: Utc::now(),
        })?;
        Ok(())
    }

    pub fn active_sessions(&self, owner_sid: &str) -> Result<Vec<Session>, EngineError> {
        let now = Utc::now();
        Ok(self
            .store
            .sessions(owner_sid)?
            .into_iter()
            .filter(|s| {
                s.starts_at <= now
                    && s.ends_at > now
                    && !matches!(s.state, SessionState::FailedOpen | SessionState::Missed)
            })
            .collect())
    }

    pub fn all_active_sessions(&self) -> Result<Vec<Session>, EngineError> {
        let now = Utc::now();
        Ok(self
            .store
            .all_sessions()?
            .into_iter()
            .filter(|s| {
                s.starts_at <= now
                    && s.ends_at > now
                    && !matches!(s.state, SessionState::FailedOpen | SessionState::Missed)
            })
            .collect())
    }

    pub fn materialize_due_schedules(&self) -> Result<Vec<Session>, EngineError> {
        let now = Utc::now();
        let existing = self.store.all_sessions()?;
        let mut created = Vec::new();
        for schedule in self.store.all_schedules()? {
            let Some((starts_at, source)) = occurrence_at(&schedule, now) else {
                continue;
            };
            if existing.iter().any(|session| {
                session.schedule_id == Some(schedule.id) && session.starts_at == starts_at
            }) {
                continue;
            }
            let Some(profile) = self
                .store
                .profile(&schedule.owner_sid, schedule.profile_id)?
            else {
                continue;
            };
            let session = Session {
                id: Uuid::new_v4(),
                owner_sid: schedule.owner_sid.clone(),
                name: schedule.name.clone(),
                targets: profile.targets,
                starts_at,
                ends_at: starts_at + Duration::minutes(i64::from(schedule.duration_minutes)),
                source,
                schedule_id: Some(schedule.id),
                state: SessionState::Active,
                strict: true,
                created_at: now,
            };
            self.start_session(&session)?;
            created.push(session);
        }
        Ok(created)
    }

    pub fn status(&self, owner_sid: &str) -> Result<EngineStatus, EngineError> {
        let schedules = self.schedules(owner_sid)?;
        Ok(EngineStatus {
            contract_version: CONTRACT_VERSION,
            service_healthy: true,
            active_sessions: self.active_sessions(owner_sid)?,
            next_schedule: schedules.into_iter().find(|s| s.enabled),
            extensions: Vec::new(),
            warnings: Vec::new(),
        })
    }

    pub fn activity(&self, owner_sid: &str) -> Result<Vec<ActivityEvent>, EngineError> {
        Ok(self.store.activity(owner_sid)?)
    }
}

fn occurrence_at(
    schedule: &Schedule,
    now: chrono::DateTime<Utc>,
) -> Option<(chrono::DateTime<Utc>, crate::SessionSource)> {
    match &schedule.kind {
        crate::ScheduleKind::OneOff { starts_at } => {
            let ends_at = *starts_at + Duration::minutes(i64::from(schedule.duration_minutes));
            (*starts_at <= now && now < ends_at)
                .then_some((*starts_at, crate::SessionSource::OneOffSchedule))
        }
        crate::ScheduleKind::Weekly {
            days,
            local_start,
            windows_timezone,
        } => {
            let timezone: Tz = windows_timezone.parse().ok()?;
            let local_now = now.with_timezone(&timezone);
            if !days.contains(&local_now.weekday()) {
                return None;
            }
            let naive = local_now.date_naive().and_time(*local_start);
            let local_occurrence = match timezone.from_local_datetime(&naive) {
                LocalResult::Single(value) => value,
                LocalResult::Ambiguous(first, _) => first,
                LocalResult::None => {
                    let mut candidate = naive;
                    loop {
                        candidate += Duration::minutes(1);
                        match timezone.from_local_datetime(&candidate) {
                            LocalResult::Single(value) | LocalResult::Ambiguous(value, _) => {
                                break value
                            }
                            LocalResult::None => continue,
                        }
                    }
                }
            };
            let starts_at = local_occurrence.with_timezone(&Utc);
            let ends_at = starts_at + Duration::minutes(i64::from(schedule.duration_minutes));
            (starts_at <= now && now < ends_at)
                .then_some((starts_at, crate::SessionSource::RecurringSchedule))
        }
    }
}

pub fn normalize_hostname(input: &str) -> Result<String, EngineError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(EngineError::InvalidHostname);
    }
    let without_scheme = trimmed.split("://").nth(1).unwrap_or(trimmed);
    let authority = without_scheme.split('/').next().unwrap_or_default();
    let without_auth = authority.rsplit('@').next().unwrap_or_default();
    let host = without_auth
        .split(':')
        .next()
        .unwrap_or_default()
        .trim_end_matches('.');
    if host.is_empty() || host.contains(char::is_whitespace) {
        return Err(EngineError::InvalidHostname);
    }
    let ascii = idna::domain_to_ascii(host)
        .map_err(|_| EngineError::InvalidHostname)?
        .to_lowercase();
    if !ascii.contains('.') || ascii.starts_with('.') || ascii.ends_with('.') {
        return Err(EngineError::InvalidHostname);
    }
    Ok(ascii)
}

pub fn hostname_matches(candidate: &str, blocked: &str) -> bool {
    let candidate = candidate.trim_end_matches('.').to_ascii_lowercase();
    let blocked = blocked.trim_end_matches('.').to_ascii_lowercase();
    candidate == blocked || candidate.ends_with(&format!(".{blocked}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SessionSource, TargetSnapshot};
    use chrono::Duration;

    #[test]
    fn normalizes_urls_and_idns() {
        assert_eq!(
            normalize_hostname("https://WWW.Example.com/path").unwrap(),
            "www.example.com"
        );
        assert_eq!(
            normalize_hostname("https://bücher.example").unwrap(),
            "xn--bcher-kva.example"
        );
        assert!(normalize_hostname("localhost").is_err());
    }

    #[test]
    fn matches_domain_boundaries() {
        assert!(hostname_matches("music.example.com", "example.com"));
        assert!(!hostname_matches("notexample.com", "example.com"));
    }

    #[test]
    fn active_sessions_are_immutable_rows() {
        let engine = Engine::new(Store::in_memory().unwrap());
        let now = Utc::now();
        let session = Session {
            id: Uuid::new_v4(),
            owner_sid: "test".into(),
            name: "Focus".into(),
            targets: TargetSnapshot {
                apps: vec![],
                sites: vec![crate::SiteTarget {
                    id: Uuid::new_v4(),
                    hostname: "example.com".into(),
                    include_subdomains: true,
                    label: None,
                }],
            },
            starts_at: now,
            ends_at: now + Duration::minutes(15),
            source: SessionSource::Timer,
            schedule_id: None,
            state: SessionState::Active,
            strict: true,
            created_at: now,
        };
        engine.start_session(&session).unwrap();
        assert_eq!(engine.active_sessions("test").unwrap().len(), 1);
        assert!(engine.start_session(&session).is_err());
    }

    #[test]
    fn due_schedule_materializes_once() {
        let engine = Engine::new(Store::in_memory().unwrap());
        let now = Utc::now();
        let profile = crate::BlockProfile {
            id: Uuid::new_v4(),
            name: "Routine targets".into(),
            targets: TargetSnapshot {
                apps: vec![],
                sites: vec![crate::SiteTarget {
                    id: Uuid::new_v4(),
                    hostname: "example.com".into(),
                    include_subdomains: true,
                    label: None,
                }],
            },
            created_at: now,
            updated_at: now,
        };
        engine.save_profile("test", &profile).unwrap();
        let schedule = crate::Schedule {
            id: Uuid::new_v4(),
            owner_sid: "test".into(),
            profile_id: profile.id,
            name: "Automatic focus".into(),
            kind: crate::ScheduleKind::OneOff {
                starts_at: now - Duration::minutes(1),
            },
            duration_minutes: 15,
            enabled: true,
            created_at: now,
            updated_at: now,
        };
        engine.save_schedule(&schedule).unwrap();
        assert_eq!(engine.materialize_due_schedules().unwrap().len(), 1);
        assert!(engine.materialize_due_schedules().unwrap().is_empty());
        assert_eq!(engine.active_sessions("test").unwrap().len(), 1);
    }
}
