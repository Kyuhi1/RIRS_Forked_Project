//! API tests against a real PostgreSQL. Needs TEST_DATABASE_URL, e.g.
//! postgres://postgres:geslo@localhost:5432/postgres. Every test gets its own new database.
use api::{router, AppState};
use axum_test::TestServer;
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection, Statement};
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;

async fn setup() -> Option<(TestServer, DatabaseConnection)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("TEST_DATABASE_URL ni nastavljen, test preskočen");
        return None;
    };
    let admin = Database::connect(&url).await.unwrap();
    let name = format!("popravi_test_{}", uuid::Uuid::new_v4().simple());
    admin.execute_unprepared(&format!("CREATE DATABASE {name}")).await.unwrap();
    let base = url.rsplit_once('/').unwrap().0;
    let db = Database::connect(format!("{base}/{name}")).await.unwrap();
    Migrator::up(&db, None).await.unwrap();
    service::seed::ensure_admin(&db, "admin@popravi.test", "admingeslo").await.unwrap();
    service::seed::seed_demo(&db, "demogeslo").await.unwrap();
    let app = router(
        AppState {
            db: db.clone(),
            jwt_secret: "test-secret".into(),
        },
        CorsLayer::new(),
    );
    Some((TestServer::new(app).unwrap(), db))
}

async fn login(s: &TestServer, email: &str, pw: &str) -> String {
    let r = s.post("/api/v1/auth/login").json(&json!({"email": email, "password": pw})).await;
    r.assert_status_ok();
    format!("Bearer {}", r.json::<Value>()["token"].as_str().unwrap())
}

async fn category(s: &TestServer, slug: &str) -> String {
    let cats: Value = s.get("/api/v1/categories").await.json();
    cats.as_array().unwrap().iter().find(|c| c["slug"] == slug).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn in_days(n: i64) -> String {
    (service::today() + chrono::Duration::days(n)).to_string()
}

fn tomorrow() -> String {
    in_days(1)
}

async fn post_job(s: &TestServer, token: &str, cat: &str) -> Value {
    let r = s
        .post("/api/v1/job-requests")
        .add_header("Authorization", token)
        .json(&json!({
            "category_id": cat, "title": "Pušča kuhinjska pipa", "description": "Pipa v kuhinji pušča že tri dni, kaplja tudi ponoči.",
            "city": "Maribor", "postal_code": "2000", "address_line": "Ulica 1", "budget_min": 40, "budget_max": 80
        }))
        .await;
    r.assert_status(axum::http::StatusCode::CREATED);
    r.json()
}

/// Walks a new job to the given status (ACCEPTED, IN_PROGRESS or COMPLETED) with the demo customer and the verified provider.
async fn job_in_status(s: &TestServer, customer: &str, provider: &str, status: &str) -> String {
    let cat = category(s, "vodovodna-dela").await;
    let id = post_job(s, customer, &cat).await["id"].as_str().unwrap().to_string();
    let quote: Value = s
        .post(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", provider)
        .json(&json!({"price": 60, "estimated_hours": 1, "earliest_start": tomorrow()}))
        .await
        .json();
    s.post(&format!("/api/v1/quotes/{}/accept", quote["id"].as_str().unwrap()))
        .add_header("Authorization", customer)
        .await
        .assert_status_ok();
    for next in ["IN_PROGRESS", "COMPLETED"] {
        if status == "ACCEPTED" || (status == "IN_PROGRESS" && next == "COMPLETED") {
            break;
        }
        s.post(&format!("/api/v1/job-requests/{id}/status"))
            .add_header("Authorization", provider)
            .json(&json!({"status": next}))
            .await
            .assert_status_ok();
    }
    id
}

async fn provider_stats(s: &TestServer, provider: &str) -> (f64, i64) {
    let p: Value = s.get("/api/v1/providers/me").add_header("Authorization", provider).await.json();
    (p["avg_rating"].as_f64().unwrap(), p["completed_jobs"].as_i64().unwrap())
}

#[tokio::test]
async fn us01_register_and_login() {
    let Some((s, db)) = setup().await else { return };
    let r = s
        .post("/api/v1/auth/register")
        .json(&json!({"email": "Nova@Primer.si", "full_name": "Nova Stranka", "password": "geslo1234", "role": "CUSTOMER"}))
        .await;
    r.assert_status(axum::http::StatusCode::CREATED);
    let r = s
        .post("/api/v1/auth/register")
        .json(&json!({"email": "nova@primer.si", "full_name": "X", "password": "geslo1234", "role": "CUSTOMER"}))
        .await;
    r.assert_status(axum::http::StatusCode::CONFLICT);
    assert_eq!(r.json::<Value>()["message"], "Račun s tem e-naslovom že obstaja.");
    let r = s
        .post("/api/v1/auth/register")
        .json(&json!({"email": "a@primer.si", "full_name": "X", "password": "geslo1234", "role": "ADMIN"}))
        .await;
    r.assert_status_bad_request();
    let r = s
        .post("/api/v1/auth/register")
        .json(&json!({"email": "b@primer.si", "full_name": "X", "password": "kratko", "role": "CUSTOMER"}))
        .await;
    r.assert_status_bad_request();
    assert_eq!(r.json::<Value>()["field"], "password");

    let row = db
        .query_one(Statement::from_string(
            db.get_database_backend(),
            "SELECT password_hash FROM users WHERE email = 'nova@primer.si'",
        ))
        .await
        .unwrap()
        .unwrap();
    let hash: String = row.try_get("", "password_hash").unwrap();
    assert!(hash.starts_with("$argon2id$"));

    let r = s
        .post("/api/v1/auth/login")
        .json(&json!({"email": "nova@primer.si", "password": "napacno123"}))
        .await;
    r.assert_status_unauthorized();
    assert_eq!(r.json::<Value>()["message"], "Napačen e-naslov ali geslo.");
    let token = login(&s, "nova@primer.si", "geslo1234").await;
    s.get("/api/v1/auth/me")
        .add_header("Authorization", &token)
        .await
        .assert_status_ok();
    s.get("/api/v1/auth/me").await.assert_status_unauthorized();

    db.execute_unprepared("UPDATE users SET is_active = false WHERE email = 'nova@primer.si'")
        .await
        .unwrap();
    s.get("/api/v1/auth/me")
        .add_header("Authorization", &token)
        .await
        .assert_status_unauthorized();
    let r = s
        .post("/api/v1/auth/login")
        .json(&json!({"email": "nova@primer.si", "password": "geslo1234"}))
        .await;
    assert_ne!(r.status_code(), axum::http::StatusCode::OK);
}

#[tokio::test]
async fn us02_to_us06_full_flow() {
    let Some((s, db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let provider = login(&s, "mojster@popravi.test", "demogeslo").await;
    let pending = login(&s, "novi.mojster@popravi.test", "demogeslo").await;
    let cat = category(&s, "vodovodna-dela").await;

    // US-02
    let bad = s
        .post("/api/v1/job-requests")
        .add_header("Authorization", &customer)
        .json(&json!({"category_id": cat, "title": "Pušča pipa", "description": "Pipa v kuhinji pušča že tri dni.", "city": "Maribor", "postal_code": "2000", "budget_min": 90, "budget_max": 50}))
        .await;
    bad.assert_status_bad_request();
    assert_eq!(bad.json::<Value>()["field"], "budget_max");
    s.post("/api/v1/job-requests")
        .add_header("Authorization", &provider)
        .json(&json!({}))
        .await
        .assert_status_unprocessable_entity();
    let job = post_job(&s, &customer, &cat).await;
    let id = job["id"].as_str().unwrap().to_string();
    assert_eq!(job["status"], "OPEN");
    assert_eq!(job["address_line"], "Ulica 1");
    let hist: Value = s
        .get(&format!("/api/v1/job-requests/{id}/history"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(hist[0]["from_status"], Value::Null);
    assert_eq!(hist[0]["to_status"], "OPEN");
    let days: Value = db
        .query_one(Statement::from_string(
            db.get_database_backend(),
            format!("SELECT (expires_at - created_at = interval '14 days') AS ok FROM job_requests WHERE id = '{id}'"),
        ))
        .await
        .unwrap()
        .unwrap()
        .try_get::<bool>("", "ok")
        .unwrap()
        .into();
    assert_eq!(days, true);

    // US-03
    let m: Value = s
        .get("/api/v1/job-requests/matching")
        .add_header("Authorization", &provider)
        .await
        .json();
    assert_eq!(m["total"], 1);
    assert_eq!(m["items"][0]["quote_sent"], false);
    assert_eq!(m["verification_status"], "VERIFIED");
    let other_cat = category(&s, "pleskanje").await;
    post_job(&s, &customer, &other_cat).await;
    let m: Value = s
        .get("/api/v1/job-requests/matching")
        .add_header("Authorization", &provider)
        .await
        .json();
    assert_eq!(m["total"], 1, "druga kategorija se ne sme pokazati");
    let d: Value = s
        .get(&format!("/api/v1/job-requests/{id}"))
        .add_header("Authorization", &provider)
        .await
        .json();
    assert_eq!(d["address_line"], Value::Null, "ulica je skrita pred sprejemom");

    // US-04
    let q = json!({"price": 60, "estimated_hours": 1, "earliest_start": tomorrow(), "message": "Pridem v torek."});
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &pending)
        .json(&q)
        .await;
    r.assert_status_forbidden();
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &provider)
        .json(&json!({"price": 0, "estimated_hours": 1, "earliest_start": tomorrow()}))
        .await;
    r.assert_status_bad_request();
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &provider)
        .json(&q)
        .await;
    r.assert_status(axum::http::StatusCode::CREATED);
    let quote_id = r.json::<Value>()["id"].as_str().unwrap().to_string();
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &provider)
        .json(&q)
        .await;
    r.assert_status(axum::http::StatusCode::CONFLICT);
    assert_eq!(r.json::<Value>()["message"], "Na to povpraševanje ste že oddali ponudbo.");
    let d: Value = s
        .get(&format!("/api/v1/job-requests/{id}"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(d["status"], "QUOTED");
    let r = s
        .put(&format!("/api/v1/quotes/{quote_id}"))
        .add_header("Authorization", &provider)
        .json(&json!({"price": 55.5, "estimated_hours": 1.5, "earliest_start": tomorrow()}))
        .await;
    r.assert_status_ok();
    assert_eq!(r.json::<Value>()["price"], 55.5);
    let m: Value = s
        .get("/api/v1/job-requests/matching")
        .add_header("Authorization", &provider)
        .await
        .json();
    assert_eq!(m["items"][0]["quote_sent"], true);
    assert_eq!(m["items"][0]["quote_count"], 1);

    // second provider so we can check REJECTED on accept
    db.execute_unprepared("UPDATE provider_profiles SET verification_status = 'VERIFIED'")
        .await
        .unwrap();
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &pending)
        .json(&json!({"price": 90, "estimated_hours": 2, "earliest_start": tomorrow()}))
        .await;
    r.assert_status(axum::http::StatusCode::CREATED);
    let other_quote = r.json::<Value>()["id"].as_str().unwrap().to_string();

    // US-05
    s.get(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &provider)
        .await
        .assert_status_forbidden();
    let qs: Value = s
        .get(&format!("/api/v1/job-requests/{id}/quotes?sort=price"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(qs.as_array().unwrap().len(), 2);
    assert_eq!(qs[0]["price"], 55.5);
    s.post(&format!("/api/v1/quotes/{quote_id}/accept"))
        .add_header("Authorization", &provider)
        .await
        .assert_status_forbidden();
    s.post(&format!("/api/v1/quotes/{quote_id}/accept"))
        .add_header("Authorization", &customer)
        .await
        .assert_status_ok();
    let qs: Value = s
        .get(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &customer)
        .await
        .json();
    let status_of = |qid: &str| qs.as_array().unwrap().iter().find(|q| q["id"] == qid).unwrap()["status"].clone();
    assert_eq!(status_of(&quote_id), "ACCEPTED");
    assert_eq!(status_of(&other_quote), "REJECTED");
    let d: Value = s
        .get(&format!("/api/v1/job-requests/{id}"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(d["status"], "ACCEPTED");
    assert_eq!(d["accepted_quote_id"], quote_id.as_str());
    s.post(&format!("/api/v1/quotes/{other_quote}/accept"))
        .add_header("Authorization", &customer)
        .await
        .assert_status(axum::http::StatusCode::CONFLICT);
    let d: Value = s
        .get(&format!("/api/v1/job-requests/{id}"))
        .add_header("Authorization", &provider)
        .await
        .json();
    assert_eq!(d["address_line"], "Ulica 1");
    assert_eq!(d["customer"]["phone"], "040 111 222");
    s.put(&format!("/api/v1/quotes/{quote_id}"))
        .add_header("Authorization", &provider)
        .json(&q)
        .await
        .assert_status(axum::http::StatusCode::CONFLICT);

    // US-06
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &provider)
        .json(&json!({"status": "COMPLETED"}))
        .await;
    r.assert_status(axum::http::StatusCode::CONFLICT);
    assert_eq!(r.json::<Value>()["message"], "Ta sprememba statusa ni dovoljena.");
    s.post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &pending)
        .json(&json!({"status": "IN_PROGRESS"}))
        .await
        .assert_status_forbidden();
    s.post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &customer)
        .json(&json!({"status": "IN_PROGRESS"}))
        .await
        .assert_status_forbidden();
    s.post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &provider)
        .json(&json!({"status": "IN_PROGRESS"}))
        .await
        .assert_status_ok();
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &customer)
        .json(&json!({"status": "CANCELLED", "note": "Ne potrebujem več."}))
        .await;
    assert_eq!(r.status_code(), axum::http::StatusCode::FORBIDDEN);
    s.post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &provider)
        .json(&json!({"status": "COMPLETED"}))
        .await
        .assert_status_ok();
    let hist: Value = s
        .get(&format!("/api/v1/job-requests/{id}/history"))
        .add_header("Authorization", &customer)
        .await
        .json();
    let steps: Vec<&str> = hist.as_array().unwrap().iter().map(|h| h["to_status"].as_str().unwrap()).collect();
    assert_eq!(steps, ["OPEN", "QUOTED", "ACCEPTED", "IN_PROGRESS", "COMPLETED"]);
    assert_eq!(hist[3]["from_status"], "ACCEPTED");
    assert_eq!(hist[3]["changed_by_name"], "Marko Kovač");
}

#[tokio::test]
async fn us06_customer_cancel_needs_reason() {
    let Some((s, _db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let other = {
        s.post("/api/v1/auth/register")
            .json(&json!({"email": "druga@primer.si", "full_name": "Druga", "password": "geslo1234", "role": "CUSTOMER"}))
            .await;
        login(&s, "druga@primer.si", "geslo1234").await
    };
    let cat = category(&s, "elektrika").await;
    let id = post_job(&s, &customer, &cat).await["id"].as_str().unwrap().to_string();
    s.get(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &other)
        .await
        .assert_status_forbidden();
    s.get(&format!("/api/v1/job-requests/{id}"))
        .add_header("Authorization", &other)
        .await
        .assert_status_forbidden();
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &customer)
        .json(&json!({"status": "CANCELLED", "note": "kratko"}))
        .await;
    r.assert_status_bad_request();
    assert_eq!(r.json::<Value>()["field"], "note");
    s.post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &other)
        .json(&json!({"status": "CANCELLED", "note": "Tuje povpraševanje"}))
        .await
        .assert_status_forbidden();
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &customer)
        .json(&json!({"status": "CANCELLED", "note": "Sem že našla mojstra."}))
        .await;
    r.assert_status_ok();
    assert_eq!(r.json::<Value>()["status"], "CANCELLED");
    s.post(&format!("/api/v1/job-requests/{id}/status"))
        .add_header("Authorization", &customer)
        .json(&json!({"status": "OPEN"}))
        .await
        .assert_status(axum::http::StatusCode::CONFLICT);
}

#[tokio::test]
async fn us04_withdraw_quote() {
    let Some((s, _db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let provider = login(&s, "mojster@popravi.test", "demogeslo").await;
    let cat = category(&s, "vodovodna-dela").await;
    let id = post_job(&s, &customer, &cat).await["id"].as_str().unwrap().to_string();
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &provider)
        .json(&json!({"price": 70, "estimated_hours": 2, "earliest_start": tomorrow()}))
        .await;
    let qid = r.json::<Value>()["id"].as_str().unwrap().to_string();
    let r = s
        .post(&format!("/api/v1/quotes/{qid}/withdraw"))
        .add_header("Authorization", &provider)
        .await;
    r.assert_status_ok();
    assert_eq!(r.json::<Value>()["status"], "WITHDRAWN");
    let mine: Value = s.get("/api/v1/quotes/mine").add_header("Authorization", &provider).await.json();
    assert_eq!(mine[0]["quote"]["status"], "WITHDRAWN");
    let d: Value = s
        .get(&format!("/api/v1/job-requests/{id}"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(d["status"], "QUOTED", "workflow nima prehoda nazaj v OPEN");
    assert_eq!(d["active_quote_count"], 0);
    let qs: Value = s
        .get(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(qs.as_array().unwrap().len(), 0);
    s.post(&format!("/api/v1/quotes/{qid}/withdraw"))
        .add_header("Authorization", &provider)
        .await
        .assert_status(axum::http::StatusCode::CONFLICT);
}

#[tokio::test]
async fn us05_sort_and_us04_date_round_trip() {
    let Some((s, db)) = setup().await else { return };
    db.execute_unprepared("UPDATE provider_profiles SET verification_status = 'VERIFIED'")
        .await
        .unwrap();
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let a = login(&s, "mojster@popravi.test", "demogeslo").await;
    let b = login(&s, "novi.mojster@popravi.test", "demogeslo").await;
    let cat = category(&s, "vodovodna-dela").await;
    let id = post_job(&s, &customer, &cat).await["id"].as_str().unwrap().to_string();
    let late = in_days(5);
    let r = s
        .post(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &a)
        .json(&json!({"price": 50, "estimated_hours": 1, "earliest_start": late}))
        .await;
    assert_eq!(r.json::<Value>()["earliest_start"], late.as_str());
    s.post(&format!("/api/v1/job-requests/{id}/quotes"))
        .add_header("Authorization", &b)
        .json(&json!({"price": 90, "estimated_hours": 1, "earliest_start": tomorrow()}))
        .await
        .assert_status(axum::http::StatusCode::CREATED);
    let by_price: Value = s
        .get(&format!("/api/v1/job-requests/{id}/quotes?sort=price"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(by_price[0]["price"], 50.0);
    assert_eq!(by_price[1]["price"], 90.0);
    let by_start: Value = s
        .get(&format!("/api/v1/job-requests/{id}/quotes?sort=start"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(by_start[0]["earliest_start"], tomorrow().as_str());
    assert_eq!(by_start[1]["earliest_start"], late.as_str());
    let d: Value = s
        .get(&format!("/api/v1/job-requests/{id}"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(d["active_quote_count"], 2);
}

#[tokio::test]
async fn us07_completed_jobs_on_complete() {
    let Some((s, _db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let provider = login(&s, "mojster@popravi.test", "demogeslo").await;
    job_in_status(&s, &customer, &provider, "IN_PROGRESS").await;
    assert_eq!(provider_stats(&s, &provider).await, (0.0, 0), "delo v teku se ne šteje");
    job_in_status(&s, &customer, &provider, "COMPLETED").await;
    assert_eq!(
        provider_stats(&s, &provider).await,
        (0.0, 1),
        "zaključeno neocenjeno delo se šteje, povprečje ostane 0"
    );
}

async fn post_review(s: &TestServer, token: &str, job_id: &str, body: Value) -> axum_test::TestResponse {
    s.post(&format!("/api/v1/job-requests/{job_id}/review"))
        .add_header("Authorization", token)
        .json(&body)
        .await
}

#[tokio::test]
async fn us07_review_flow() {
    let Some((s, _db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let provider = login(&s, "mojster@popravi.test", "demogeslo").await;
    let id = job_in_status(&s, &customer, &provider, "COMPLETED").await;

    let r = post_review(&s, &customer, &id, json!({"rating": 5, "comment": "  Hitro in čisto.  "})).await;
    r.assert_status(axum::http::StatusCode::CREATED);
    let review: Value = r.json();
    assert_eq!(review["rating"], 5);
    assert_eq!(review["comment"], "Hitro in čisto.");
    assert_eq!(review["can_edit"], true);

    // AC3: job is REVIEWED and the transition is in the history
    let job: Value = s
        .get(&format!("/api/v1/job-requests/{id}"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(job["status"], "REVIEWED");
    let hist: Value = s
        .get(&format!("/api/v1/job-requests/{id}/history"))
        .add_header("Authorization", &customer)
        .await
        .json();
    let last = hist.as_array().unwrap().last().unwrap();
    assert_eq!(
        (last["from_status"].as_str(), last["to_status"].as_str()),
        (Some("COMPLETED"), Some("REVIEWED"))
    );

    // AC4: stats are recalculated
    assert_eq!(provider_stats(&s, &provider).await, (5.0, 1));

    // AC3: only one review per job
    let r = post_review(&s, &customer, &id, json!({"rating": 3})).await;
    r.assert_status(axum::http::StatusCode::CONFLICT);
    assert_eq!(r.json::<Value>()["code"], "REVIEW_EXISTS");
}

#[tokio::test]
async fn us07_review_rules() {
    let Some((s, _db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let provider = login(&s, "mojster@popravi.test", "demogeslo").await;
    let admin = login(&s, "admin@popravi.test", "admingeslo").await;
    s.post("/api/v1/auth/register")
        .json(&json!({"email": "druga@primer.si", "full_name": "Druga Stranka", "password": "geslo1234", "role": "CUSTOMER"}))
        .await
        .assert_status(axum::http::StatusCode::CREATED);
    let other = login(&s, "druga@primer.si", "geslo1234").await;

    // AC1: only for COMPLETED jobs
    let running = job_in_status(&s, &customer, &provider, "IN_PROGRESS").await;
    post_review(&s, &customer, &running, json!({"rating": 4}))
        .await
        .assert_status(axum::http::StatusCode::CONFLICT);

    let id = job_in_status(&s, &customer, &provider, "COMPLETED").await;
    // AC1: only the customer who owns the job
    for token in [&provider, &admin, &other] {
        post_review(&s, token, &id, json!({"rating": 4})).await.assert_status_forbidden();
    }
    post_review(&s, &customer, &uuid::Uuid::new_v4().to_string(), json!({"rating": 4}))
        .await
        .assert_status_not_found();

    // AC2: rating 1 to 5 as a whole number, comment up to 1000 chars
    for bad in [json!(0), json!(6), json!(4.5)] {
        let r = post_review(&s, &customer, &id, json!({"rating": bad})).await;
        r.assert_status_bad_request();
        assert_eq!(r.json::<Value>()["field"], "rating");
    }
    let r = post_review(&s, &customer, &id, json!({"rating": 4, "comment": "a".repeat(1001)})).await;
    r.assert_status_bad_request();
    assert_eq!(r.json::<Value>()["field"], "comment");

    // nothing was saved by the failed attempts, a valid review with 1000 chars and no comment works
    let r = post_review(&s, &customer, &id, json!({"rating": 4, "comment": "a".repeat(1000)})).await;
    r.assert_status(axum::http::StatusCode::CREATED);
    let blank = job_in_status(&s, &customer, &provider, "COMPLETED").await;
    let r = post_review(&s, &customer, &blank, json!({"rating": 2, "comment": "   "})).await;
    r.assert_status(axum::http::StatusCode::CREATED);
    assert_eq!(r.json::<Value>()["comment"], Value::Null);
}

#[tokio::test]
async fn us07_read_review() {
    let Some((s, _db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let provider = login(&s, "mojster@popravi.test", "demogeslo").await;
    let matching = login(&s, "novi.mojster@popravi.test", "demogeslo").await;
    let admin = login(&s, "admin@popravi.test", "admingeslo").await;
    let id = job_in_status(&s, &customer, &provider, "COMPLETED").await;
    let get = |token: String| {
        let s = &s;
        let id = id.clone();
        async move {
            s.get(&format!("/api/v1/job-requests/{id}/review"))
                .add_header("Authorization", token)
                .await
        }
    };

    // before the review the answer is null
    let r = get(customer.clone()).await;
    r.assert_status_ok();
    assert_eq!(r.json::<Value>(), Value::Null);

    post_review(&s, &customer, &id, json!({"rating": 4, "comment": "V redu."}))
        .await
        .assert_status(axum::http::StatusCode::CREATED);
    let mine: Value = get(customer.clone()).await.json();
    assert_eq!((mine["rating"].as_i64(), mine["can_edit"].as_bool()), (Some(4), Some(true)));

    // the reviewed provider and the admin see it but cannot edit
    for token in [&provider, &admin] {
        let r: Value = get(token.clone()).await.json();
        assert_eq!((r["comment"].as_str(), r["can_edit"].as_bool()), (Some("V redu."), Some(false)));
    }
    // a provider that only matches the job's category and area does not
    get(matching.clone()).await.assert_status_forbidden();
    s.get(&format!("/api/v1/job-requests/{}/review", uuid::Uuid::new_v4()))
        .add_header("Authorization", &customer)
        .await
        .assert_status_not_found();
}

async fn put_review(s: &TestServer, token: &str, review_id: &str, body: Value) -> axum_test::TestResponse {
    s.put(&format!("/api/v1/reviews/{review_id}"))
        .add_header("Authorization", token)
        .json(&body)
        .await
}

/// Moves the review's first submit time back, relative to the database clock.
async fn age_review(db: &DatabaseConnection, review_id: &str, interval: &str) {
    db.execute_unprepared(&format!(
        "UPDATE reviews SET created_at = now() - interval '{interval}' WHERE id = '{review_id}'"
    ))
    .await
    .unwrap();
}

#[tokio::test]
async fn us07_edit_window() {
    let Some((s, db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let provider = login(&s, "mojster@popravi.test", "demogeslo").await;
    let id = job_in_status(&s, &customer, &provider, "COMPLETED").await;
    let review: Value = post_review(&s, &customer, &id, json!({"rating": 2, "comment": "Zamuda."}))
        .await
        .json();
    let rid = review["id"].as_str().unwrap().to_string();

    // AC5: within 7 days the author can change rating and comment, the job stays REVIEWED
    let r = put_review(&s, &customer, &rid, json!({"rating": 4, "comment": "Zamuda, a dobro delo."})).await;
    r.assert_status_ok();
    assert_eq!(
        (r.json::<Value>()["rating"].as_i64(), r.json::<Value>()["comment"].as_str()),
        (Some(4), Some("Zamuda, a dobro delo."))
    );
    assert_eq!(provider_stats(&s, &provider).await, (4.0, 1), "povprečje se preračuna po popravku");
    let job: Value = s
        .get(&format!("/api/v1/job-requests/{id}"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!(job["status"], "REVIEWED");

    // same validation as on submit, only the author, unknown review is 404
    let r = put_review(&s, &customer, &rid, json!({"rating": 6})).await;
    r.assert_status_bad_request();
    assert_eq!(r.json::<Value>()["field"], "rating");
    put_review(&s, &provider, &rid, json!({"rating": 5}))
        .await
        .assert_status_forbidden();
    put_review(&s, &customer, &uuid::Uuid::new_v4().to_string(), json!({"rating": 5}))
        .await
        .assert_status_not_found();

    // 6 days 23 hours after the first submit it still works
    age_review(&db, &rid, "6 days 23 hours").await;
    put_review(&s, &customer, &rid, json!({"rating": 5})).await.assert_status_ok();

    // AC5: after 7 days backend returns 403 and can_edit is false
    age_review(&db, &rid, "7 days").await;
    let r = put_review(&s, &customer, &rid, json!({"rating": 1})).await;
    r.assert_status_forbidden();
    assert_eq!(r.json::<Value>()["message"], "Oceno je mogoče popraviti samo 7 dni po oddaji.");
    let now: Value = s
        .get(&format!("/api/v1/job-requests/{id}/review"))
        .add_header("Authorization", &customer)
        .await
        .json();
    assert_eq!((now["rating"].as_i64(), now["can_edit"].as_bool()), (Some(5), Some(false)));
}

#[tokio::test]
async fn us07_avg_rating() {
    let Some((s, _db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let provider = login(&s, "mojster@popravi.test", "demogeslo").await;
    for rating in [5, 4, 4] {
        let id = job_in_status(&s, &customer, &provider, "COMPLETED").await;
        post_review(&s, &customer, &id, json!({"rating": rating}))
            .await
            .assert_status(axum::http::StatusCode::CREATED);
    }
    // AC4: (5 + 4 + 4) / 3 = 4.33, rounded to 2 decimals
    assert_eq!(provider_stats(&s, &provider).await, (4.33, 3));
}

async fn profile_id(s: &TestServer, provider: &str) -> String {
    let p: Value = s.get("/api/v1/providers/me").add_header("Authorization", provider).await.json();
    p["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn us09_public_profile() {
    let Some((s, db)) = setup().await else { return };
    let verified = profile_id(&s, &login(&s, "mojster@popravi.test", "demogeslo").await).await;
    let pending = profile_id(&s, &login(&s, "novi.mojster@popravi.test", "demogeslo").await).await;

    // AC1, AC4: visible without a token, with the fields from the story
    let r = s.get(&format!("/api/v1/providers/{verified}")).await;
    r.assert_status_ok();
    let p: Value = r.json();
    assert_eq!(p["id"], verified.as_str());
    for f in [
        "business_name",
        "description",
        "service_city",
        "category_names",
        "avg_rating",
        "completed_jobs",
    ] {
        assert!(!p[f].is_null(), "manjka {f}");
    }
    assert!(!p["category_names"].as_array().unwrap().is_empty());
    // AC3: no contact data, tax number or postal codes
    for f in ["phone", "email", "tax_number", "service_postal_codes", "user_id"] {
        assert!(p.get(f).is_none(), "{f} ne sme biti javen");
    }

    // AC4: only verified providers with an active account, everything else is 404
    s.get(&format!("/api/v1/providers/{pending}")).await.assert_status_not_found();
    s.get(&format!("/api/v1/providers/{}", uuid::Uuid::new_v4()))
        .await
        .assert_status_not_found();
    db.execute_unprepared(&format!(
        "UPDATE users SET is_active = false WHERE id = (SELECT user_id FROM provider_profiles WHERE id = '{verified}')"
    ))
    .await
    .unwrap();
    s.get(&format!("/api/v1/providers/{verified}")).await.assert_status_not_found();
}

#[tokio::test]
async fn us09_public_reviews() {
    let Some((s, db)) = setup().await else { return };
    let customer = login(&s, "stranka@popravi.test", "demogeslo").await;
    let provider = login(&s, "mojster@popravi.test", "demogeslo").await;
    let id = profile_id(&s, &provider).await;
    // 12 reviews, "ocena 0" is the oldest; the newest one ("ocena 11") is then hidden
    for i in 0..12 {
        let job = job_in_status(&s, &customer, &provider, "COMPLETED").await;
        post_review(&s, &customer, &job, json!({"rating": i % 5 + 1, "comment": format!("ocena {i}")}))
            .await
            .assert_status(axum::http::StatusCode::CREATED);
        db.execute_unprepared(&format!(
            "UPDATE reviews SET created_at = now() - interval '{} minutes' WHERE job_request_id = '{job}'",
            60 - i
        ))
        .await
        .unwrap();
    }
    db.execute_unprepared("UPDATE reviews SET is_hidden = true WHERE comment = 'ocena 11'")
        .await
        .unwrap();

    let get = |page: &str| s.get(&format!("/api/v1/providers/{id}/reviews{page}"));
    let comments = |p: &Value| -> Vec<String> {
        p["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["comment"].as_str().unwrap().to_string())
            .collect()
    };

    // AC2: newest first, 10 per page, hidden one is not shown and not counted
    let p1: Value = get("").await.json();
    assert_eq!(p1["total"], 11);
    assert_eq!(p1["page"], 1);
    assert_eq!(p1["page_size"], 10);
    assert_eq!(comments(&p1), (1..=10).rev().map(|i| format!("ocena {i}")).collect::<Vec<_>>());
    let r = &p1["items"][0];
    assert_eq!(r["customer_name"], "Ana N.");
    assert_eq!(r["rating"], 1); // "ocena 10" got rating 10 % 5 + 1
    assert!(r.get("customer_id").is_none() && r.get("email").is_none());

    let p2: Value = get("?page=2").await.json();
    assert_eq!(comments(&p2), vec!["ocena 0"]);
    let p0: Value = get("?page=0").await.json();
    assert_eq!(p0["page"], 1);
    assert_eq!(comments(&p0), comments(&p1));
    let p99: Value = get("?page=99").await.json();
    assert!(p99["items"].as_array().unwrap().is_empty());
    assert_eq!(p99["total"], 11);

    // the same 404 rule as the profile
    let pending = profile_id(&s, &login(&s, "novi.mojster@popravi.test", "demogeslo").await).await;
    s.get(&format!("/api/v1/providers/{pending}/reviews"))
        .await
        .assert_status_not_found();
}
