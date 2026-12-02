use crate::error::{AppError, AppResult};
use chrono::{DateTime, FixedOffset};
use entity::{provider_category, provider_profile, review, service_category, user, UserRole, VerificationStatus};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait, ModelTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Statement, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, ToSchema)]
pub struct ProviderProfileDto {
    pub id: Uuid,
    pub business_name: String,
    pub tax_number: String,
    pub description: String,
    pub service_city: String,
    pub service_postal_codes: Vec<String>,
    pub category_ids: Vec<Uuid>,
    pub category_names: Vec<String>,
    pub verification_status: VerificationStatus,
    pub avg_rating: f64,
    pub completed_jobs: i32,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ProviderProfileInput {
    pub business_name: String,
    pub tax_number: String,
    pub description: String,
    pub service_city: String,
    pub service_postal_codes: Vec<String>,
    pub category_ids: Vec<Uuid>,
}

/// Public profile (US-09). Without tax number, postal codes, phone and e-mail (spec 002, rule 3).
#[derive(Debug, Serialize, ToSchema)]
pub struct PublicProviderDto {
    pub id: Uuid,
    pub business_name: String,
    pub description: String,
    pub service_city: String,
    pub category_names: Vec<String>,
    pub avg_rating: f64,
    pub completed_jobs: i32,
}

pub const REVIEWS_PAGE_SIZE: u64 = 10;

#[derive(Debug, Serialize, ToSchema)]
pub struct PublicReviewDto {
    pub id: Uuid,
    pub rating: i16,
    pub comment: Option<String>,
    pub created_at: DateTime<FixedOffset>,
    /// first name and initial of the surname, e.g. "Ana N."
    pub customer_name: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PublicReviewPage {
    pub items: Vec<PublicReviewDto>,
    pub page: u64,
    pub page_size: u64,
    pub total: u64,
}

/// "Ana Novak" becomes "Ana N.", only the first name stays as it is (spec 002, rule 5).
pub fn short_name(full_name: &str) -> String {
    let mut parts = full_name.split_whitespace();
    let first = parts.next().unwrap_or_default();
    match parts.last().and_then(|l| l.chars().next()) {
        Some(c) => format!("{first} {c}."),
        None => first.to_string(),
    }
}

pub fn valid_postal_code(p: &str) -> bool {
    p.len() == 4 && p.chars().all(|c| c.is_ascii_digit())
}

pub async fn profile_for_user<C: ConnectionTrait>(db: &C, u: &user::Model) -> AppResult<provider_profile::Model> {
    if u.role != UserRole::Provider {
        return Err(AppError::forbidden("To je na voljo samo izvajalcem."));
    }
    provider_profile::Entity::find()
        .filter(provider_profile::Column::UserId.eq(u.id))
        .one(db)
        .await?
        .ok_or_else(AppError::not_found)
}

pub async fn to_dto<C: ConnectionTrait>(db: &C, p: provider_profile::Model) -> AppResult<ProviderProfileDto> {
    let cats = p.find_related(service_category::Entity).all(db).await?;
    Ok(ProviderProfileDto {
        id: p.id,
        business_name: p.business_name,
        tax_number: p.tax_number,
        description: p.description,
        service_city: p.service_city,
        service_postal_codes: p.service_postal_codes,
        category_ids: cats.iter().map(|c| c.id).collect(),
        category_names: cats.into_iter().map(|c| c.name).collect(),
        verification_status: p.verification_status,
        avg_rating: crate::f(p.avg_rating),
        completed_jobs: p.completed_jobs,
    })
}

/// Profile that anyone may see: verified and with an active account. Otherwise 404, so it is not revealed
/// that the account exists (spec 002, rule 2).
pub async fn public_profile<C: ConnectionTrait>(db: &C, id: Uuid) -> AppResult<provider_profile::Model> {
    let found = provider_profile::Entity::find_by_id(id)
        .filter(provider_profile::Column::VerificationStatus.eq(VerificationStatus::Verified))
        .find_also_related(user::Entity)
        .one(db)
        .await?;
    match found {
        Some((p, Some(u))) if u.is_active => Ok(p),
        _ => Err(AppError::not_found()),
    }
}

pub async fn get_public(db: &DatabaseConnection, id: Uuid) -> AppResult<PublicProviderDto> {
    let p = public_profile(db, id).await?;
    let cats = p.find_related(service_category::Entity).all(db).await?;
    Ok(PublicProviderDto {
        id: p.id,
        business_name: p.business_name,
        description: p.description,
        service_city: p.service_city,
        category_names: cats.into_iter().map(|c| c.name).collect(),
        avg_rating: crate::f(p.avg_rating),
        completed_jobs: p.completed_jobs,
    })
}

/// Visible reviews of a public profile, newest first, 10 per page (spec 002, rules 4 and 5).
pub async fn public_reviews(db: &DatabaseConnection, id: Uuid, page: u64) -> AppResult<PublicReviewPage> {
    let p = public_profile(db, id).await?;
    let page = page.max(1);
    let q = review::Entity::find()
        .filter(review::Column::ProviderId.eq(p.id))
        .filter(review::Column::IsHidden.eq(false));
    let total = q.clone().count(db).await?;
    let rows = q
        .order_by_desc(review::Column::CreatedAt)
        .order_by_asc(review::Column::Id)
        .offset((page - 1) * REVIEWS_PAGE_SIZE)
        .limit(REVIEWS_PAGE_SIZE)
        .all(db)
        .await?;
    let customers = user::Entity::find()
        .filter(user::Column::Id.is_in(rows.iter().map(|r| r.customer_id)))
        .all(db)
        .await?;
    let items = rows
        .into_iter()
        .map(|r| PublicReviewDto {
            customer_name: customers
                .iter()
                .find(|u| u.id == r.customer_id)
                .map(|u| short_name(&u.full_name))
                .unwrap_or_default(),
            id: r.id,
            rating: r.rating,
            comment: r.comment,
            created_at: r.created_at,
        })
        .collect();
    Ok(PublicReviewPage {
        items,
        page,
        page_size: REVIEWS_PAGE_SIZE,
        total,
    })
}

pub async fn get_mine(db: &DatabaseConnection, u: &user::Model) -> AppResult<ProviderProfileDto> {
    let p = profile_for_user(db, u).await?;
    to_dto(db, p).await
}

/// Provider edits his own profile. Verification status is not changed here.
pub async fn update_mine(db: &DatabaseConnection, u: &user::Model, input: ProviderProfileInput) -> AppResult<ProviderProfileDto> {
    let p = profile_for_user(db, u).await?;
    let name = input.business_name.trim().to_string();
    if name.is_empty() || name.chars().count() > 150 {
        return Err(AppError::field("business_name", "Vpišite naziv."));
    }
    if input.tax_number.trim().chars().count() > 20 {
        return Err(AppError::field("tax_number", "Davčna številka je predolga."));
    }
    if input.service_city.trim().chars().count() > 100 {
        return Err(AppError::field("service_city", "Kraj je predolg."));
    }
    let mut codes: Vec<String> = input
        .service_postal_codes
        .iter()
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .collect();
    if codes.iter().any(|c| !valid_postal_code(c)) {
        return Err(AppError::field("service_postal_codes", "Poštna številka mora imeti 4 števke."));
    }
    codes.sort();
    codes.dedup();
    let mut cat_ids = input.category_ids.clone();
    cat_ids.sort();
    cat_ids.dedup();
    let active = service_category::Entity::find()
        .filter(service_category::Column::Id.is_in(cat_ids.clone()))
        .filter(service_category::Column::IsActive.eq(true))
        .all(db)
        .await?;
    if active.len() != cat_ids.len() {
        return Err(AppError::field("category_ids", "Izberite aktivne kategorije."));
    }
    let txn = db.begin().await?;
    let mut am: provider_profile::ActiveModel = p.into();
    am.business_name = Set(name);
    am.tax_number = Set(input.tax_number.trim().to_string());
    am.description = Set(input.description.trim().to_string());
    am.service_city = Set(input.service_city.trim().to_string());
    am.service_postal_codes = Set(codes);
    let p = am.update(&txn).await?;
    provider_category::Entity::delete_many()
        .filter(provider_category::Column::ProviderProfileId.eq(p.id))
        .exec(&txn)
        .await?;
    for c in cat_ids {
        provider_category::ActiveModel {
            provider_profile_id: Set(p.id),
            category_id: Set(c),
        }
        .insert(&txn)
        .await?;
    }
    let dto = to_dto(&txn, p).await?;
    txn.commit().await?;
    Ok(dto)
}

/// Recalculates avg_rating (visible reviews, 2 decimals) and completed_jobs (jobs in COMPLETED or REVIEWED).
/// Call after a job is completed and after a review is created or changed, see spec 001 rules 7 and 8.
pub async fn recompute_stats<C: ConnectionTrait>(db: &C, provider_id: Uuid) -> AppResult<()> {
    db.execute(Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"UPDATE provider_profiles p SET
            avg_rating = COALESCE((SELECT ROUND(AVG(r.rating), 2) FROM reviews r WHERE r.provider_id = p.id AND NOT r.is_hidden), 0),
            completed_jobs = (SELECT COUNT(*) FROM job_requests j JOIN quotes q ON q.id = j.accepted_quote_id
                              WHERE q.provider_id = p.id AND j.status IN ('COMPLETED', 'REVIEWED'))
        WHERE p.id = $1"#,
        [provider_id.into()],
    ))
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_name_is_first_name_and_initial() {
        assert_eq!(short_name("Ana Novak"), "Ana N.");
        assert_eq!(short_name("Ana"), "Ana");
        assert_eq!(short_name("  Ana  Marija   Novak "), "Ana N.");
        assert_eq!(short_name("Žan Čeh"), "Žan Č.");
        assert_eq!(short_name(""), "");
    }
}
