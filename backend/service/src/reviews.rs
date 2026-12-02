//! Provider reviews after a finished job, see docs/specs/001-ocena-izvajalca.
use crate::error::{AppError, AppResult};
use chrono::{DateTime, Duration, FixedOffset, Utc};
use entity::review;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// How long the customer can still change the review after the first submit.
pub const EDIT_DAYS: i64 = 7;
pub const COMMENT_MAX_CHARS: usize = 1000;

#[derive(Debug, Deserialize, ToSchema)]
pub struct ReviewInput {
    /// whole number from 1 to 5. f64 so that 4.5 gives our 400 with field, not axum's 422
    pub rating: f64,
    pub comment: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReviewDto {
    pub id: Uuid,
    pub job_request_id: Uuid,
    pub rating: i16,
    pub comment: Option<String>,
    pub created_at: DateTime<FixedOffset>,
    pub editable_until: DateTime<FixedOffset>,
    /// true only for the author before editable_until
    pub can_edit: bool,
}

/// Checks the input and returns the rating and the trimmed comment (empty becomes None).
pub fn validate(input: &ReviewInput) -> AppResult<(i16, Option<String>)> {
    let r = input.rating;
    if !r.is_finite() || r.fract() != 0.0 || !(1.0..=5.0).contains(&r) {
        return Err(AppError::field("rating", "Ocena mora biti celo število od 1 do 5."));
    }
    let comment = input.comment.as_deref().map(str::trim).filter(|c| !c.is_empty()).map(String::from);
    if comment.as_ref().is_some_and(|c| c.chars().count() > COMMENT_MAX_CHARS) {
        return Err(AppError::field("comment", "Komentar ima lahko največ 1000 znakov."));
    }
    Ok((r as i16, comment))
}

pub fn editable_until(created_at: DateTime<FixedOffset>) -> DateTime<FixedOffset> {
    created_at + Duration::days(EDIT_DAYS)
}

/// The review can be changed while less than 7 days have passed since it was first submitted.
pub fn can_edit(created_at: DateTime<FixedOffset>, now: DateTime<Utc>) -> bool {
    now < editable_until(created_at)
}

pub fn to_dto(r: review::Model, user_id: Uuid, now: DateTime<Utc>) -> ReviewDto {
    ReviewDto {
        id: r.id,
        job_request_id: r.job_request_id,
        rating: r.rating,
        can_edit: r.customer_id == user_id && can_edit(r.created_at, now),
        editable_until: editable_until(r.created_at),
        created_at: r.created_at,
        comment: r.comment,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(rating: f64, comment: Option<&str>) -> ReviewInput {
        ReviewInput {
            rating,
            comment: comment.map(String::from),
        }
    }

    fn field(i: ReviewInput) -> Option<String> {
        validate(&i).unwrap_err().field
    }

    #[test]
    fn rating_must_be_whole_number_from_1_to_5() {
        assert_eq!(validate(&input(1.0, None)).unwrap().0, 1);
        assert_eq!(validate(&input(5.0, None)).unwrap().0, 5);
        for bad in [0.0, 6.0, 4.5, -1.0, f64::NAN] {
            assert_eq!(field(input(bad, None)).as_deref(), Some("rating"), "rating {bad}");
        }
    }

    #[test]
    fn comment_max_1000_chars() {
        let ok = "č".repeat(1000);
        assert_eq!(validate(&input(4.0, Some(&ok))).unwrap().1, Some(ok));
        let long = "č".repeat(1001);
        assert_eq!(field(input(4.0, Some(&long))).as_deref(), Some("comment"));
    }

    #[test]
    fn blank_comment_is_none() {
        assert_eq!(validate(&input(3.0, Some("   "))).unwrap().1, None);
        assert_eq!(validate(&input(3.0, None)).unwrap().1, None);
        assert_eq!(validate(&input(3.0, Some("  Super  "))).unwrap().1.as_deref(), Some("Super"));
    }

    #[test]
    fn edit_window_is_7_days_from_first_submit() {
        let created = Utc::now().fixed_offset();
        let now = created.with_timezone(&Utc);
        assert!(can_edit(created, now));
        assert!(can_edit(created, now + Duration::days(6) + Duration::hours(23)));
        assert!(!can_edit(created, now + Duration::days(7)));
        assert!(!can_edit(created, now + Duration::days(8)));
    }
}
