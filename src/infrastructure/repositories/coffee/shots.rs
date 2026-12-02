use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{AssertSqlSafe, QueryBuilder, query_as};

use crate::domain::RepositoryError;
use crate::domain::ids::{BagId, GearId, ShotId};
use crate::domain::repositories::ShotRepository;
use crate::domain::shots::{NewShot, Shot, ShotSensory, UpdateShot};
use crate::infrastructure::database::{DatabasePool, DatabaseTransaction};
use crate::infrastructure::repositories::coffee::brews::SqlBrewRepository;
use crate::infrastructure::repositories::macros::push_update_field;

/// Columns shared by every shot query, the backup export and restore.
pub(crate) const SHOT_COLUMNS: &str = "id, bag_id, grinder_id, machine_id, portafilter_id, \
    basket_id, grind_setting, dose, beverage_mass, target_dose, target_beverage_mass, shot_time, \
    preinfusion_time, temp_setpoint, temp_measured, tds, extraction_yield, profile, stop_reason, \
    notes, enjoyment, sensory_json, created_at, updated_at";

fn unexpected(err: sqlx::Error) -> RepositoryError {
    RepositoryError::unexpected(err.to_string())
}

pub(crate) fn encode_sensory(sensory: &ShotSensory) -> Option<String> {
    if sensory.is_empty() {
        return None;
    }
    match serde_json::to_string(sensory) {
        Ok(json) => Some(json),
        Err(err) => {
            tracing::warn!(error = %err, "failed to encode shot sensory feedback");
            None
        }
    }
}

#[derive(Clone)]
pub struct SqlShotRepository {
    pool: DatabasePool,
}

impl SqlShotRepository {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }

    /// Same inventory rules as brews: deduct on create, re-balance when the
    /// bag or dose changes.
    async fn reconcile_inventory(
        tx: &mut DatabaseTransaction<'_>,
        id: ShotId,
        changes: &UpdateShot,
    ) -> Result<f64, RepositoryError> {
        let (old_bag, old_dose, credit): (i64, f64, f64) =
            sqlx::query_as("SELECT bag_id, dose, inventory_deducted FROM shots WHERE id = ?")
                .bind(id.into_inner())
                .fetch_optional(&mut **tx)
                .await
                .map_err(unexpected)?
                .ok_or(RepositoryError::NotFound)?;
        SqlBrewRepository::rebalance_stock(
            tx,
            BagId::new(old_bag),
            old_dose,
            credit,
            changes.bag_id,
            changes.dose,
        )
        .await
    }
}

#[async_trait]
impl ShotRepository for SqlShotRepository {
    async fn insert(&self, shot: NewShot) -> Result<Shot, RepositoryError> {
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(unexpected)?;
        let deducted = SqlBrewRepository::deduct_stock(&mut tx, shot.bag_id, shot.dose).await?;
        let created_at = shot.created_at.unwrap_or_else(Utc::now);

        let query = format!(
            "INSERT INTO shots (bag_id, grinder_id, machine_id, portafilter_id, basket_id, \
             grind_setting, dose, beverage_mass, target_dose, target_beverage_mass, shot_time, \
             preinfusion_time, temp_setpoint, temp_measured, tds, extraction_yield, profile, \
             stop_reason, notes, enjoyment, sensory_json, created_at, updated_at, inventory_deducted) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             RETURNING {SHOT_COLUMNS}"
        );
        let record = query_as::<_, ShotRecord>(AssertSqlSafe(query))
            .bind(shot.bag_id.into_inner())
            .bind(shot.grinder_id.into_inner())
            .bind(shot.machine_id.into_inner())
            .bind(shot.portafilter_id.map(GearId::into_inner))
            .bind(shot.basket_id.map(GearId::into_inner))
            .bind(shot.grind_setting)
            .bind(shot.dose)
            .bind(shot.beverage_mass)
            .bind(shot.target_dose)
            .bind(shot.target_beverage_mass)
            .bind(shot.shot_time)
            .bind(shot.preinfusion_time)
            .bind(shot.temp_setpoint)
            .bind(shot.temp_measured)
            .bind(shot.tds)
            .bind(shot.extraction_yield)
            .bind(shot.profile)
            .bind(shot.stop_reason)
            .bind(shot.notes)
            .bind(shot.enjoyment)
            .bind(encode_sensory(&shot.sensory))
            .bind(created_at)
            .bind(created_at)
            .bind(deducted)
            .fetch_one(&mut *tx)
            .await
            .map_err(unexpected)?;

        tx.commit().await.map_err(unexpected)?;
        Ok(record.into())
    }

    async fn get(&self, id: ShotId) -> Result<Shot, RepositoryError> {
        let query = format!("SELECT {SHOT_COLUMNS} FROM shots WHERE id = ?");
        query_as::<_, ShotRecord>(AssertSqlSafe(query))
            .bind(id.into_inner())
            .fetch_optional(&self.pool)
            .await
            .map_err(unexpected)?
            .map(Shot::from)
            .ok_or(RepositoryError::NotFound)
    }

    async fn list(&self) -> Result<Vec<Shot>, RepositoryError> {
        let query = format!("SELECT {SHOT_COLUMNS} FROM shots ORDER BY created_at DESC, id DESC");
        let records = query_as::<_, ShotRecord>(AssertSqlSafe(query))
            .fetch_all(&self.pool)
            .await
            .map_err(unexpected)?;
        Ok(records.into_iter().map(Shot::from).collect())
    }

    async fn update(&self, id: ShotId, changes: UpdateShot) -> Result<Shot, RepositoryError> {
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(unexpected)?;
        let credit = Self::reconcile_inventory(&mut tx, id, &changes).await?;

        let mut builder = QueryBuilder::new("UPDATE shots SET updated_at = CURRENT_TIMESTAMP");
        builder.push(", inventory_deducted = ");
        builder.push_bind(credit);
        let mut sep = true;
        let gear_id = |value: Option<Option<GearId>>| value.map(|v| v.map(GearId::into_inner));

        push_update_field!(
            builder,
            sep,
            "bag_id",
            changes.bag_id.map(BagId::into_inner)
        );
        push_update_field!(
            builder,
            sep,
            "grinder_id",
            changes.grinder_id.map(GearId::into_inner)
        );
        push_update_field!(
            builder,
            sep,
            "machine_id",
            changes.machine_id.map(GearId::into_inner)
        );
        push_update_field!(
            builder,
            sep,
            "portafilter_id",
            gear_id(changes.portafilter_id)
        );
        push_update_field!(builder, sep, "basket_id", gear_id(changes.basket_id));
        push_update_field!(builder, sep, "grind_setting", changes.grind_setting);
        push_update_field!(builder, sep, "dose", changes.dose);
        push_update_field!(builder, sep, "beverage_mass", changes.beverage_mass);
        push_update_field!(builder, sep, "target_dose", changes.target_dose);
        push_update_field!(
            builder,
            sep,
            "target_beverage_mass",
            changes.target_beverage_mass
        );
        push_update_field!(builder, sep, "shot_time", changes.shot_time);
        push_update_field!(builder, sep, "preinfusion_time", changes.preinfusion_time);
        push_update_field!(builder, sep, "temp_setpoint", changes.temp_setpoint);
        push_update_field!(builder, sep, "temp_measured", changes.temp_measured);
        push_update_field!(builder, sep, "tds", changes.tds);
        push_update_field!(builder, sep, "extraction_yield", changes.extraction_yield);
        push_update_field!(builder, sep, "profile", changes.profile);
        push_update_field!(builder, sep, "stop_reason", changes.stop_reason);
        push_update_field!(builder, sep, "notes", changes.notes);
        push_update_field!(builder, sep, "enjoyment", changes.enjoyment);
        push_update_field!(
            builder,
            sep,
            "sensory_json",
            changes.sensory.as_ref().map(encode_sensory)
        );
        push_update_field!(builder, sep, "created_at", changes.created_at);
        let _ = sep;

        builder.push(" WHERE id = ");
        builder.push_bind(id.into_inner());
        builder.push(" RETURNING ");
        builder.push(SHOT_COLUMNS);

        let record = builder
            .build_query_as::<ShotRecord>()
            .fetch_optional(&mut *tx)
            .await
            .map_err(unexpected)?
            .ok_or(RepositoryError::NotFound)?;

        tx.commit().await.map_err(unexpected)?;
        Ok(record.into())
    }

    async fn delete(&self, id: ShotId) -> Result<(), RepositoryError> {
        let result = sqlx::query("DELETE FROM shots WHERE id = ?")
            .bind(id.into_inner())
            .execute(&self.pool)
            .await
            .map_err(unexpected)?;
        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }
}

#[derive(sqlx::FromRow)]
pub(crate) struct ShotRecord {
    id: i64,
    bag_id: i64,
    grinder_id: i64,
    machine_id: i64,
    portafilter_id: Option<i64>,
    basket_id: Option<i64>,
    grind_setting: Option<f64>,
    dose: f64,
    beverage_mass: Option<f64>,
    target_dose: Option<f64>,
    target_beverage_mass: Option<f64>,
    shot_time: Option<f64>,
    preinfusion_time: Option<f64>,
    temp_setpoint: Option<f64>,
    temp_measured: Option<f64>,
    tds: Option<f64>,
    extraction_yield: Option<f64>,
    profile: Option<String>,
    stop_reason: Option<String>,
    notes: Option<String>,
    enjoyment: Option<u8>,
    sensory_json: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<ShotRecord> for Shot {
    fn from(r: ShotRecord) -> Self {
        let sensory = r
            .sensory_json
            .as_deref()
            .and_then(|raw| match serde_json::from_str(raw) {
                Ok(sensory) => Some(sensory),
                Err(err) => {
                    tracing::warn!(shot_id = r.id, error = %err, "invalid shot sensory JSON");
                    None
                }
            })
            .unwrap_or_default();
        Shot {
            id: ShotId::new(r.id),
            bag_id: BagId::new(r.bag_id),
            grinder_id: GearId::new(r.grinder_id),
            machine_id: GearId::new(r.machine_id),
            portafilter_id: r.portafilter_id.map(GearId::new),
            basket_id: r.basket_id.map(GearId::new),
            grind_setting: r.grind_setting,
            dose: r.dose,
            beverage_mass: r.beverage_mass,
            target_dose: r.target_dose,
            target_beverage_mass: r.target_beverage_mass,
            shot_time: r.shot_time,
            preinfusion_time: r.preinfusion_time,
            temp_setpoint: r.temp_setpoint,
            temp_measured: r.temp_measured,
            tds: r.tds,
            extraction_yield: r.extraction_yield,
            profile: r.profile,
            stop_reason: r.stop_reason,
            notes: r.notes,
            enjoyment: r.enjoyment,
            sensory,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}
