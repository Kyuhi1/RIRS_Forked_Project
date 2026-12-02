//! Provider reviews after a finished job, see docs/specs/001-ocena-izvajalca.
use crate::error::{AppError, AppResult};
use crate::workflow::{self, Actor};
use chrono::{DateTime, Duration, FixedOffset, Utc};
use entity::{quote, review, user, JobStatus, UserRole};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QuerySelect, TransactionTrait,
};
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

fn review_exists() -> AppError {
    AppError::new(409, "REVIEW_EXISTS", "Za to delo je ocena že oddana.")
}

/// Customer reviews the provider of a finished job. Spec 001 rules 1 to 7.
pub async fn create(db: &DatabaseConnection, u: &user::Model, job_id: Uuid, input: ReviewInput) -> AppResult<ReviewDto> {
    let txn = db.begin().await?;
    // 404 if the job does not exist, 403 if the user cannot see it; the row stays locked until commit
    let a = crate::jobs::access(&txn, u, job_id, true).await?;
    if !a.is_owner {
        return Err(AppError::forbidden("Oceno lahko odda samo stranka, ki je objavila povpraševanje."));
    }
    let (rating, comment) = validate(&input)?;
    let existing = review::Entity::find()
        .filter(review::Column::JobRequestId.eq(job_id))
        .one(&txn)
        .await?;
    if existing.is_some() {
        return Err(review_exists());
    }
    if a.job.status != JobStatus::Completed {
        return Err(AppError::invalid_transition());
    }
    let accepted = quote::Entity::find_by_id(a.job.accepted_quote_id.unwrap_or_default())
        .one(&txn)
        .await?
        .ok_or_else(AppError::invalid_transition)?;
    let now = Utc::now();
    let r = review::ActiveModel {
        id: Set(Uuid::new_v4()),
        job_request_id: Set(job_id),
        customer_id: Set(u.id),
        provider_id: Set(accepted.provider_id),
        rating: Set(rating),
        comment: Set(comment),
        provider_reply: Set(None),
        is_hidden: Set(false),
        created_at: Set(now.fixed_offset()),
    }
    .insert(&txn)
    .await?;
    workflow::apply(&txn, a.job, JobStatus::Reviewed, Actor::OwnerCustomer, u.id, None, None).await?;
    crate::providers::recompute_stats(&txn, accepted.provider_id).await?;
    txn.commit().await?;
    Ok(to_dto(r, u.id, now))
}

/// The review of a job, or None before it is given. Only the customer, the reviewed provider and the admin see it.
pub async fn get_for_job(db: &DatabaseConnection, u: &user::Model, job_id: Uuid) -> AppResult<Option<ReviewDto>> {
    let a = crate::jobs::access(db, u, job_id, false).await?;
    // access() also lets in providers that only match the job, they must not see the review
    if !(a.is_owner || a.is_accepted_provider(u) || u.role == UserRole::Admin) {
        return Err(AppError::forbidden("Do ocene tega dela nimate dostopa."));
    }
    let r = review::Entity::find()
        .filter(review::Column::JobRequestId.eq(job_id))
        .one(db)
        .await?;
    Ok(r.map(|r| to_dto(r, u.id, Utc::now())))
}

/// The author changes rating and comment within 7 days of the first submit. Spec 001 rules 9 to 11.
pub async fn update(db: &DatabaseConnection, u: &user::Model, review_id: Uuid, input: ReviewInput) -> AppResult<ReviewDto> {
    let txn = db.begin().await?;
    let r = review::Entity::find_by_id(review_id)
        .lock_exclusive()
        .one(&txn)
        .await?
        .ok_or_else(AppError::not_found)?;
    if r.customer_id != u.id {
        return Err(AppError::forbidden("Oceno lahko popravi samo stranka, ki jo je oddala."));
    }
    let now = Utc::now();
    if !can_edit(r.created_at, now) {
        return Err(AppError::forbidden("Oceno je mogoče popraviti samo 7 dni po oddaji."));
    }
    let (rating, comment) = validate(&input)?;
    let provider_id = r.provider_id;
    let mut am: review::ActiveModel = r.into();
    am.rating = Set(rating);
    am.comment = Set(comment);
    let r = am.update(&txn).await?;
    crate::providers::recompute_stats(&txn, provider_id).await?;
    txn.commit().await?;
    Ok(to_dto(r, u.id, now))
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
