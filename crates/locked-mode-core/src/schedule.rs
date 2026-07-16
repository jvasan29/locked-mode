use crate::{Schedule, MAX_SESSION_MINUTES};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ScheduleValidationError {
    #[error("duration must be between 1 and 1440 minutes")]
    InvalidDuration,
    #[error("weekly schedules require at least one day")]
    MissingWeekday,
    #[error("schedule name is required")]
    MissingName,
    #[error("timezone is required")]
    MissingTimezone,
}

pub fn validate_schedule(schedule: &Schedule) -> Result<(), ScheduleValidationError> {
    if schedule.duration_minutes == 0 || schedule.duration_minutes > MAX_SESSION_MINUTES {
        return Err(ScheduleValidationError::InvalidDuration);
    }
    if schedule.name.trim().is_empty() {
        return Err(ScheduleValidationError::MissingName);
    }
    if let crate::ScheduleKind::Weekly {
        days,
        windows_timezone,
        ..
    } = &schedule.kind
    {
        if days.is_empty() {
            return Err(ScheduleValidationError::MissingWeekday);
        }
        if windows_timezone.trim().is_empty() {
            return Err(ScheduleValidationError::MissingTimezone);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScheduleKind;
    use chrono::Utc;
    use uuid::Uuid;

    fn schedule(duration_minutes: u32) -> Schedule {
        let now = Utc::now();
        Schedule {
            id: Uuid::new_v4(),
            owner_sid: "test".into(),
            profile_id: Uuid::new_v4(),
            name: "Routine".into(),
            kind: ScheduleKind::OneOff { starts_at: now },
            duration_minutes,
            enabled: true,
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn duration_is_bounded() {
        assert_eq!(
            validate_schedule(&schedule(0)),
            Err(ScheduleValidationError::InvalidDuration)
        );
        assert_eq!(
            validate_schedule(&schedule(1441)),
            Err(ScheduleValidationError::InvalidDuration)
        );
        assert!(validate_schedule(&schedule(25)).is_ok());
    }
}
