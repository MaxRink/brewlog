use brewlog::domain::bags::Bag;
use brewlog::domain::gear::Gear;
use brewlog::domain::shots::Shot;
use brewlog::infrastructure::database::Database;
use reqwest::{Client, StatusCode};
use serde_json::{Value, json};

use crate::helpers::{
    TestApp, create_default_bag, create_default_gear, create_default_roast, create_default_roaster,
    spawn_app_with_auth, spawn_app_with_espresso,
};

async fn send(
    app: &TestApp,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
) -> reqwest::Response {
    let mut request = Client::new()
        .request(method, app.api_url(path))
        .bearer_auth(app.auth_token.as_ref().unwrap());
    if let Some(body) = body {
        request = request.json(&body);
    }
    request.send().await.unwrap()
}

async fn bag_and_gear(app: &TestApp) -> (Bag, Gear, Gear, Gear) {
    let roaster = create_default_roaster(app).await;
    let roast = create_default_roast(app, roaster.id).await;
    let bag = create_default_bag(app, roast.id).await;
    let grinder = create_default_gear(app, "grinder", "Turin", "DF64").await;
    let machine = create_default_gear(app, "espresso_machine", "Lelit", "Bianca").await;
    let basket = create_default_gear(app, "basket", "IMS", "18g").await;
    (bag, grinder, machine, basket)
}

#[tokio::test]
async fn shots_are_rejected_when_espresso_is_disabled() {
    let app = spawn_app_with_auth().await;

    for (method, path, body) in [
        (reqwest::Method::GET, "/shots", None),
        (reqwest::Method::GET, "/shots/1", None),
        (
            reqwest::Method::POST,
            "/shots",
            Some(json!({"bag_id": 1, "grinder_id": 1, "machine_id": 1, "dose": 18.0})),
        ),
        (
            reqwest::Method::PUT,
            "/shots/1",
            Some(json!({"dose": 18.0})),
        ),
        (reqwest::Method::DELETE, "/shots/1", None),
        (
            reqwest::Method::POST,
            "/gear",
            Some(json!({"category": "espresso_machine", "make": "Lelit", "model": "Bianca"})),
        ),
    ] {
        let response = send(&app, method.clone(), path, body).await;
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{method} {path}"
        );
        let body: Value = response.json().await.unwrap();
        assert!(
            body.to_string().contains("BREWLOG_ESPRESSO"),
            "{method} {path}: {body}"
        );
    }

    // Filter gear is unaffected by the flag.
    let response = send(
        &app,
        reqwest::Method::POST,
        "/gear",
        Some(json!({"category": "grinder", "make": "Comandante", "model": "C40"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn espresso_schema_exists_without_the_flag() {
    // Migrations never look at BREWLOG_ESPRESSO; enabling it later needs no migration.
    let db = Database::connect("sqlite::memory:").await.unwrap();
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM shots")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(count, 0);
    sqlx::query("INSERT INTO gear (category, make, model) VALUES ('espresso_machine', 'A', 'B'), ('portafilter', 'C', 'D'), ('basket', 'E', 'F')")
        .execute(db.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn gear_rebuild_migration_keeps_existing_brews_intact() {
    use sqlx::sqlite::SqliteConnectOptions;
    use std::str::FromStr;

    let dir = tempfile::TempDir::new().unwrap();
    let url = format!("sqlite://{}", dir.path().join("brewlog.db").display());

    // Build a database as it was before the espresso migrations.
    {
        let options = SqliteConnectOptions::from_str(&url)
            .unwrap()
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();
        sqlx::migrate!("./migrations")
            .run_to(9, &pool)
            .await
            .unwrap();
        for statement in [
            "INSERT INTO roasters (name, country) VALUES ('Test', 'GB')",
            "INSERT INTO roasts (roaster_id, name) VALUES (1, 'Test')",
            "INSERT INTO bags (roast_id, amount, remaining) VALUES (1, 250, 250)",
            "INSERT INTO gear (category, make, model) VALUES ('grinder', 'G', 'G'), ('brewer', 'B', 'B'), ('filter_paper', 'F', 'F')",
            "INSERT INTO brews (bag_id, coffee_weight, grinder_id, grind_setting, brewer_id, filter_paper_id, water_volume, water_temp) VALUES (1, 15, 1, 20, 2, 3, 250, 92)",
        ] {
            sqlx::query(statement).execute(&pool).await.unwrap();
        }
        pool.close().await;
    }

    let db = Database::connect(&url).await.unwrap();
    let (filter_paper_id,): (Option<i64>,) =
        sqlx::query_as("SELECT filter_paper_id FROM brews WHERE id = 1")
            .fetch_one(db.pool())
            .await
            .unwrap();
    assert_eq!(filter_paper_id, Some(3), "ON DELETE SET NULL must not fire");

    let gear: Vec<(i64, String)> = sqlx::query_as("SELECT id, category FROM gear ORDER BY id")
        .fetch_all(db.pool())
        .await
        .unwrap();
    assert_eq!(gear.len(), 3);
    assert_eq!(gear[2], (3, "filter_paper".to_string()));

    let foreign_keys: i64 = sqlx::query_scalar("PRAGMA foreign_keys")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(
        foreign_keys, 1,
        "foreign keys must be back on after the migration"
    );
    let violations: Vec<(String, i64, String, i64)> = sqlx::query_as("PRAGMA foreign_key_check")
        .fetch_all(db.pool())
        .await
        .unwrap();
    assert!(violations.is_empty(), "{violations:?}");

    // Brews still reference gear: deleting a used grinder is refused.
    assert!(
        sqlx::query("DELETE FROM gear WHERE id = 1")
            .execute(db.pool())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn espresso_shot_round_trips_without_water_input() {
    let app = spawn_app_with_espresso().await;
    let (bag, grinder, machine, basket) = bag_and_gear(&app).await;

    let response = send(
        &app,
        reqwest::Method::POST,
        "/shots",
        Some(json!({
            "bag_id": bag.id,
            "grinder_id": grinder.id,
            "machine_id": machine.id,
            "basket_id": basket.id,
            "grind_setting": 2.75,
            "dose": 18.2,
            "beverage_mass": 36.4,
            "target_beverage_mass": 36.0,
            "shot_time": 27.5,
            "temp_setpoint": 93.0,
            "tds": 9.1,
            "stop_reason": "weight",
            "enjoyment": 4,
            "sensory": {"sourness": 2, "sweetness": 4, "tasting_temp": 55.5}
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let shot: Shot = response.json().await.unwrap();

    assert_eq!(shot.dose, 18.2);
    assert_eq!(shot.beverage_mass, Some(36.4));
    assert_eq!(shot.shot_time, Some(27.5));
    assert_eq!(shot.grind_setting, Some(2.75));
    assert_eq!(shot.basket_id, Some(basket.id));
    assert_eq!(shot.portafilter_id, None);
    // Unknown stays unknown: nothing is derived or defaulted to zero.
    assert_eq!(shot.preinfusion_time, None);
    assert_eq!(shot.temp_measured, None);
    assert_eq!(shot.extraction_yield, None);
    assert_eq!(shot.target_dose, None);
    assert_eq!(shot.sensory.tasting_temp, Some(55.5));
    assert_eq!(shot.sensory.body, None);

    let fetched: Shot = send(
        &app,
        reqwest::Method::GET,
        &format!("/shots/{}", shot.id),
        None,
    )
    .await
    .json()
    .await
    .unwrap();
    assert_eq!(
        serde_json::to_value(&fetched).unwrap(),
        serde_json::to_value(&shot).unwrap()
    );

    // The dose comes out of the bag like a brew.
    let bag_after: Value = send(
        &app,
        reqwest::Method::GET,
        &format!("/bags/{}", bag.id),
        None,
    )
    .await
    .json()
    .await
    .unwrap();
    let remaining = bag_after["remaining"].as_f64().unwrap();
    assert!((remaining - (250.0 - 18.2)).abs() < 1e-9, "{remaining}");

    // Clear a value, edit sensory feedback, leave the rest alone.
    let response = send(
        &app,
        reqwest::Method::PUT,
        &format!("/shots/{}", shot.id),
        Some(json!({"beverage_mass": null, "sensory": {"body": 5}, "notes": "sweet, syrupy"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let updated: Shot = response.json().await.unwrap();
    assert_eq!(updated.beverage_mass, None);
    assert_eq!(updated.sensory.body, Some(5));
    assert_eq!(updated.sensory.sourness, None);
    assert_eq!(updated.notes.as_deref(), Some("sweet, syrupy"));
    assert_eq!(updated.shot_time, Some(27.5));
    assert_eq!(updated.dose, 18.2);

    let list: Vec<Shot> = send(&app, reqwest::Method::GET, "/shots", None)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(list.len(), 1);

    let response = send(
        &app,
        reqwest::Method::DELETE,
        &format!("/shots/{}", shot.id),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let response = send(
        &app,
        reqwest::Method::GET,
        &format!("/shots/{}", shot.id),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn invalid_shot_values_are_rejected() {
    let app = spawn_app_with_espresso().await;
    let (bag, grinder, machine, _) = bag_and_gear(&app).await;
    let base = json!({"bag_id": bag.id, "grinder_id": grinder.id, "machine_id": machine.id});

    for extra in [
        json!({"dose": 0.0}),
        json!({"dose": 18.0, "beverage_mass": -1.0}),
        json!({"dose": 18.0, "enjoyment": 6}),
        json!({"dose": 18.0, "sensory": {"bitterness": 0}}),
    ] {
        let mut body = base.clone();
        body.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let response = send(&app, reqwest::Method::POST, "/shots", Some(body)).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{extra}");
    }
}

#[tokio::test]
async fn backup_round_trips_shots_and_omits_them_when_absent() {
    let empty = spawn_app_with_auth().await;
    let backup: Value = send(&empty, reqwest::Method::GET, "/backup", None)
        .await
        .json()
        .await
        .unwrap();
    assert!(backup.get("shots").is_none(), "no shots key without shots");

    let source = spawn_app_with_espresso().await;
    let (bag, grinder, machine, _) = bag_and_gear(&source).await;
    let shot: Shot = send(
        &source,
        reqwest::Method::POST,
        "/shots",
        Some(json!({
            "bag_id": bag.id, "grinder_id": grinder.id, "machine_id": machine.id,
            "dose": 18.0, "beverage_mass": 36.0, "sensory": {"body": 4}
        })),
    )
    .await
    .json()
    .await
    .unwrap();

    let backup: Value = send(&source, reqwest::Method::GET, "/backup", None)
        .await
        .json()
        .await
        .unwrap();
    assert_eq!(backup["shots"].as_array().unwrap().len(), 1);

    let target = spawn_app_with_espresso().await;
    let response = send(
        &target,
        reqwest::Method::POST,
        "/backup/restore",
        Some(backup),
    )
    .await;
    assert!(response.status().is_success(), "{}", response.status());
    let restored: Shot = send(
        &target,
        reqwest::Method::GET,
        &format!("/shots/{}", shot.id),
        None,
    )
    .await
    .json()
    .await
    .unwrap();
    assert_eq!(
        serde_json::to_value(&restored).unwrap(),
        serde_json::to_value(&shot).unwrap()
    );
}
