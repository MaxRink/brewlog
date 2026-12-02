//! Espresso shots. A `Shot` sits next to `Brew` and never changes it.
//!
//! All masses are grams, temperatures degrees Celsius, and times seconds.
//! `None` always means "unknown", never zero. Measured values and recipe
//! targets are separate fields, and extraction values are only stored when
//! measured, never derived.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::domain::brews::deserialize_nullable_update;
use crate::domain::ids::{BagId, GearId, ShotId};

/// Optional post-shot tasting feedback. Scores run from 1 (low) to 5 (high).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShotSensory {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sourness: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bitterness: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sweetness: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<u8>,
    /// Temperature of the drink when tasted, distinct from brew temperature.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tasting_temp: Option<f64>,
}

impl ShotSensory {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shot {
    pub id: ShotId,
    pub bag_id: BagId,
    pub grinder_id: GearId,
    pub machine_id: GearId,
    pub portafilter_id: Option<GearId>,
    pub basket_id: Option<GearId>,
    pub grind_setting: Option<f64>,
    /// Ground coffee in the basket (g).
    pub dose: f64,
    /// Beverage output mass (g). Not input water volume.
    pub beverage_mass: Option<f64>,
    pub target_dose: Option<f64>,
    pub target_beverage_mass: Option<f64>,
    /// Seconds from pump start to pump stop, preinfusion included.
    pub shot_time: Option<f64>,
    pub preinfusion_time: Option<f64>,
    pub temp_setpoint: Option<f64>,
    pub temp_measured: Option<f64>,
    /// Measured total dissolved solids (%).
    pub tds: Option<f64>,
    /// Measured extraction yield (%).
    pub extraction_yield: Option<f64>,
    pub profile: Option<String>,
    pub stop_reason: Option<String>,
    pub notes: Option<String>,
    /// Overall enjoyment, 1 to 5.
    pub enjoyment: Option<u8>,
    #[serde(default)]
    pub sensory: ShotSensory,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewShot {
    pub bag_id: BagId,
    pub grinder_id: GearId,
    pub machine_id: GearId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portafilter_id: Option<GearId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basket_id: Option<GearId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grind_setting: Option<f64>,
    pub dose: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beverage_mass: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_dose: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_beverage_mass: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot_time: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preinfusion_time: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temp_setpoint: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temp_measured: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tds: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extraction_yield: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enjoyment: Option<u8>,
    #[serde(default, skip_serializing_if = "ShotSensory::is_empty")]
    pub sensory: ShotSensory,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
}

/// Partial update. For nullable fields, omission leaves the value unchanged
/// and an explicit `null` clears it. `sensory` replaces the whole object.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[allow(clippy::option_option)] // Outer option tracks presence; inner option tracks null.
pub struct UpdateShot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bag_id: Option<BagId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grinder_id: Option<GearId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine_id: Option<GearId>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub portafilter_id: Option<Option<GearId>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub basket_id: Option<Option<GearId>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub grind_setting: Option<Option<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dose: Option<f64>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub beverage_mass: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_dose: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_beverage_mass: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub shot_time: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub preinfusion_time: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub temp_setpoint: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub temp_measured: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub tds: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub extraction_yield: Option<Option<f64>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub profile: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub stop_reason: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub notes: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "deserialize_nullable_update",
        skip_serializing_if = "Option::is_none"
    )]
    pub enjoyment: Option<Option<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensory: Option<ShotSensory>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
}

fn check_dose(dose: f64) -> Result<(), String> {
    if dose.is_finite() && dose > 0.0 {
        Ok(())
    } else {
        Err("dose must be finite and greater than zero".to_string())
    }
}

fn check_measurements(values: &[(&str, Option<f64>)]) -> Result<(), String> {
    for (name, value) in values {
        if let Some(v) = value
            && (!v.is_finite() || *v < 0.0)
        {
            return Err(format!("{name} must be finite and not negative"));
        }
    }
    Ok(())
}

fn check_scores(values: &[(&str, Option<u8>)]) -> Result<(), String> {
    for (name, value) in values {
        if let Some(v) = value
            && !(1..=5).contains(v)
        {
            return Err(format!("{name} must be between 1 and 5"));
        }
    }
    Ok(())
}

impl ShotSensory {
    fn validate(&self) -> Result<(), String> {
        check_scores(&[
            ("sourness", self.sourness),
            ("bitterness", self.bitterness),
            ("sweetness", self.sweetness),
            ("body", self.body),
        ])?;
        // Tasting temperature may be below zero for iced drinks; only reject NaN/inf.
        match self.tasting_temp {
            Some(t) if !t.is_finite() => Err("tasting_temp must be finite".to_string()),
            _ => Ok(()),
        }
    }
}

impl NewShot {
    pub fn validate(&self) -> Result<(), String> {
        check_dose(self.dose)?;
        check_measurements(&[
            ("grind_setting", self.grind_setting),
            ("beverage_mass", self.beverage_mass),
            ("target_dose", self.target_dose),
            ("target_beverage_mass", self.target_beverage_mass),
            ("shot_time", self.shot_time),
            ("preinfusion_time", self.preinfusion_time),
            ("temp_setpoint", self.temp_setpoint),
            ("temp_measured", self.temp_measured),
            ("tds", self.tds),
            ("extraction_yield", self.extraction_yield),
        ])?;
        check_scores(&[("enjoyment", self.enjoyment)])?;
        self.sensory.validate()
    }
}

impl UpdateShot {
    pub fn validate(&self) -> Result<(), String> {
        if let Some(dose) = self.dose {
            check_dose(dose)?;
        }
        check_measurements(&[
            ("grind_setting", self.grind_setting.flatten()),
            ("beverage_mass", self.beverage_mass.flatten()),
            ("target_dose", self.target_dose.flatten()),
            ("target_beverage_mass", self.target_beverage_mass.flatten()),
            ("shot_time", self.shot_time.flatten()),
            ("preinfusion_time", self.preinfusion_time.flatten()),
            ("temp_setpoint", self.temp_setpoint.flatten()),
            ("temp_measured", self.temp_measured.flatten()),
            ("tds", self.tds.flatten()),
            ("extraction_yield", self.extraction_yield.flatten()),
        ])?;
        check_scores(&[("enjoyment", self.enjoyment.flatten())])?;
        self.sensory.as_ref().map_or(Ok(()), ShotSensory::validate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_distinguishes_omitted_null_and_value() {
        let update: UpdateShot =
            serde_json::from_value(serde_json::json!({"beverage_mass": null})).unwrap();
        assert_eq!(update.beverage_mass, Some(None));
        assert_eq!(update.shot_time, None);

        let update: UpdateShot =
            serde_json::from_value(serde_json::json!({"beverage_mass": 36.4})).unwrap();
        assert_eq!(update.beverage_mass, Some(Some(36.4)));
    }

    #[test]
    fn validation_rejects_bad_values() {
        let base = NewShot {
            bag_id: BagId::new(1),
            grinder_id: GearId::new(1),
            machine_id: GearId::new(2),
            portafilter_id: None,
            basket_id: None,
            grind_setting: None,
            dose: 18.0,
            beverage_mass: None,
            target_dose: None,
            target_beverage_mass: None,
            shot_time: None,
            preinfusion_time: None,
            temp_setpoint: None,
            temp_measured: None,
            tds: None,
            extraction_yield: None,
            profile: None,
            stop_reason: None,
            notes: None,
            enjoyment: None,
            sensory: ShotSensory::default(),
            created_at: None,
        };
        assert!(base.validate().is_ok());
        assert!(
            NewShot {
                dose: 0.0,
                ..base.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            NewShot {
                beverage_mass: Some(-1.0),
                ..base.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            NewShot {
                enjoyment: Some(6),
                ..base.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            NewShot {
                sensory: ShotSensory {
                    body: Some(0),
                    ..ShotSensory::default()
                },
                ..base
            }
            .validate()
            .is_err()
        );
    }
}
