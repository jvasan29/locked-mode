use chrono::{DateTime, NaiveTime, Utc, Weekday};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const CONTRACT_VERSION: u16 = 1;
pub const MAX_SESSION_MINUTES: u32 = 24 * 60;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AppIdentity {
    Package {
        package_family_name: String,
    },
    Signed {
        publisher_thumbprint: String,
        product_name: String,
        original_filename: String,
    },
    Unsigned {
        canonical_path: String,
        sha256: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppTarget {
    pub id: Uuid,
    pub display_name: String,
    pub identity: AppIdentity,
    pub executable_path: Option<String>,
    pub icon_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SiteTarget {
    pub id: Uuid,
    pub hostname: String,
    pub include_subdomains: bool,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TargetSnapshot {
    pub apps: Vec<AppTarget>,
    pub sites: Vec<SiteTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BlockProfile {
    pub id: Uuid,
    pub name: String,
    pub targets: TargetSnapshot,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ScheduleKind {
    OneOff {
        starts_at: DateTime<Utc>,
    },
    Weekly {
        days: Vec<Weekday>,
        local_start: NaiveTime,
        windows_timezone: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Schedule {
    pub id: Uuid,
    pub owner_sid: String,
    pub profile_id: Uuid,
    pub name: String,
    pub kind: ScheduleKind,
    pub duration_minutes: u32,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SessionSource {
    Timer,
    OneOffSchedule,
    RecurringSchedule,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SessionState {
    Pending,
    Active,
    Completed,
    FailedOpen,
    Missed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: Uuid,
    pub owner_sid: String,
    pub name: String,
    pub targets: TargetSnapshot,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub source: SessionSource,
    #[serde(default)]
    pub schedule_id: Option<Uuid>,
    pub state: SessionState,
    pub strict: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    pub id: Uuid,
    pub owner_sid: String,
    pub target_id: Option<Uuid>,
    pub event_type: String,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionConnection {
    pub browser: String,
    pub profile: String,
    pub connected: bool,
    pub private_access: bool,
    pub last_seen: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub contract_version: u16,
    pub service_healthy: bool,
    pub active_sessions: Vec<Session>,
    pub next_schedule: Option<Schedule>,
    pub extensions: Vec<ExtensionConnection>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "camelCase")]
pub enum EngineRequest {
    GetStatus {
        owner_sid: String,
    },
    DiscoverApps,
    ListProfiles {
        owner_sid: String,
    },
    SaveProfile {
        owner_sid: String,
        profile: BlockProfile,
    },
    StartSession {
        session: Session,
    },
    ListSchedules {
        owner_sid: String,
    },
    SaveSchedule {
        schedule: Schedule,
    },
    DeleteFutureSchedule {
        owner_sid: String,
        schedule_id: Uuid,
    },
    ListActivity {
        owner_sid: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "camelCase")]
pub enum EngineResponse {
    Status(EngineStatus),
    Apps(Vec<AppTarget>),
    Profiles(Vec<BlockProfile>),
    Schedules(Vec<Schedule>),
    Activity(Vec<ActivityEvent>),
    Saved,
    Error { code: String, message: String },
}
