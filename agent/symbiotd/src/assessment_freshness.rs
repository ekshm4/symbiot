//! Freshness classification for retained assessment sources. Trust and completeness stay separate.
use chrono::{DateTime, Utc};
use serde_json::{json, Value};

pub const INVENTORY_MAX_AGE_SECS: i64 = 24 * 60 * 60;
pub const VULNERABILITY_MAX_AGE_SECS: i64 = 30 * 24 * 60 * 60;
const FUTURE_TOLERANCE_SECS: i64 = 5 * 60;

pub fn classify(observed_at: Option<&str>, max_age_secs: i64, now: DateTime<Utc>) -> Value {
    let Some(observed_at) = observed_at else {
        return json!({"state":"unknown","age_secs":null,"max_age_secs":max_age_secs,
            "reason":"No source observation time is available."});
    };
    let Ok(observed) = DateTime::parse_from_rfc3339(observed_at) else {
        return json!({"state":"unknown","age_secs":null,"max_age_secs":max_age_secs,
            "reason":"The source observation time is invalid."});
    };
    let age = now
        .signed_duration_since(observed.with_timezone(&Utc))
        .num_seconds();
    if age < -FUTURE_TOLERANCE_SECS {
        return json!({"state":"clock_skew","age_secs":null,"max_age_secs":max_age_secs,
            "reason":"The source time is ahead of this Agent's clock."});
    }
    let age = age.max(0);
    if age > max_age_secs {
        json!({"state":"stale","age_secs":age,"max_age_secs":max_age_secs,
            "reason":"The source is older than its freshness limit."})
    } else {
        json!({"state":"current","age_secs":age,"max_age_secs":max_age_secs,
            "reason":"The source is within its freshness limit."})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, TimeZone};

    #[test]
    fn assessment_sources_expire_without_becoming_passing_checks() {
        let now = Utc.with_ymd_and_hms(2026, 10, 20, 12, 0, 0).unwrap();
        let current = (now - Duration::seconds(INVENTORY_MAX_AGE_SECS)).to_rfc3339();
        let stale = (now - Duration::seconds(INVENTORY_MAX_AGE_SECS + 1)).to_rfc3339();
        assert_eq!(
            classify(Some(&current), INVENTORY_MAX_AGE_SECS, now)["state"],
            "current"
        );
        assert_eq!(
            classify(Some(&stale), INVENTORY_MAX_AGE_SECS, now)["state"],
            "stale"
        );
        assert_eq!(
            classify(Some("not-a-time"), INVENTORY_MAX_AGE_SECS, now)["state"],
            "unknown"
        );
        let future = (now + Duration::minutes(6)).to_rfc3339();
        assert_eq!(
            classify(Some(&future), INVENTORY_MAX_AGE_SECS, now)["state"],
            "clock_skew"
        );
        assert_eq!(
            classify(None, INVENTORY_MAX_AGE_SECS, now)["age_secs"],
            Value::Null
        );
    }
}
