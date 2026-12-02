use anyhow::Result;
use clap::{Args, Subcommand};

use super::macros::{define_delete_command, define_get_command};
use super::parse_created_at;
use super::print_json;
use crate::domain::ids::{BagId, GearId, ShotId};
use crate::domain::shots::{NewShot, ShotSensory, UpdateShot};
use crate::infrastructure::client::BrewlogClient;

#[derive(Debug, Subcommand)]
pub enum ShotCommands {
    /// Add a new espresso shot
    Add(AddShotCommand),
    /// List all shots
    List,
    /// Get a shot by ID
    Get(GetShotCommand),
    /// Update a shot (only the given fields change)
    Update(UpdateShotCommand),
    /// Delete a shot
    Delete(DeleteShotCommand),
}

pub async fn run(client: &BrewlogClient, cmd: ShotCommands) -> Result<()> {
    match cmd {
        ShotCommands::Add(c) => add_shot(client, c).await,
        ShotCommands::List => print_json(&client.shots().list().await?),
        ShotCommands::Get(c) => get_shot(client, c).await,
        ShotCommands::Update(c) => update_shot(client, c).await,
        ShotCommands::Delete(c) => delete_shot(client, c).await,
    }
}

/// Optional shot fields shared by `add` and `update`. Units: grams, seconds, degrees Celsius.
#[derive(Debug, Args)]
pub struct ShotFields {
    #[arg(long)]
    pub portafilter_id: Option<i64>,
    #[arg(long)]
    pub basket_id: Option<i64>,
    #[arg(long)]
    pub grind_setting: Option<f64>,
    /// Beverage output mass in grams
    #[arg(long)]
    pub beverage_mass: Option<f64>,
    #[arg(long)]
    pub target_dose: Option<f64>,
    #[arg(long)]
    pub target_beverage_mass: Option<f64>,
    /// Seconds from pump start to pump stop, preinfusion included
    #[arg(long)]
    pub shot_time: Option<f64>,
    #[arg(long)]
    pub preinfusion_time: Option<f64>,
    #[arg(long)]
    pub temp_setpoint: Option<f64>,
    #[arg(long)]
    pub temp_measured: Option<f64>,
    /// Measured TDS in percent
    #[arg(long)]
    pub tds: Option<f64>,
    /// Measured extraction yield in percent
    #[arg(long)]
    pub extraction_yield: Option<f64>,
    #[arg(long)]
    pub profile: Option<String>,
    #[arg(long)]
    pub stop_reason: Option<String>,
    #[arg(long)]
    pub notes: Option<String>,
    /// Overall enjoyment, 1 to 5
    #[arg(long)]
    pub enjoyment: Option<u8>,
    #[arg(long)]
    pub sourness: Option<u8>,
    #[arg(long)]
    pub bitterness: Option<u8>,
    #[arg(long)]
    pub sweetness: Option<u8>,
    #[arg(long)]
    pub body: Option<u8>,
    /// Drink temperature when tasted
    #[arg(long)]
    pub tasting_temp: Option<f64>,
    /// Override creation timestamp (e.g. 2025-08-05T10:00:00Z or 2025-08-05)
    #[arg(long)]
    pub created_at: Option<String>,
}

impl ShotFields {
    fn sensory(&self) -> ShotSensory {
        ShotSensory {
            sourness: self.sourness,
            bitterness: self.bitterness,
            sweetness: self.sweetness,
            body: self.body,
            tasting_temp: self.tasting_temp,
        }
    }
}

#[derive(Debug, Args)]
pub struct AddShotCommand {
    #[arg(long)]
    pub bag_id: i64,
    #[arg(long)]
    pub grinder_id: i64,
    #[arg(long)]
    pub machine_id: i64,
    /// Ground coffee dose in grams
    #[arg(long)]
    pub dose: f64,
    #[command(flatten)]
    pub fields: ShotFields,
}

pub async fn add_shot(client: &BrewlogClient, command: AddShotCommand) -> Result<()> {
    let f = command.fields;
    let sensory = f.sensory();
    let payload = NewShot {
        bag_id: BagId::new(command.bag_id),
        grinder_id: GearId::new(command.grinder_id),
        machine_id: GearId::new(command.machine_id),
        portafilter_id: f.portafilter_id.map(GearId::new),
        basket_id: f.basket_id.map(GearId::new),
        grind_setting: f.grind_setting,
        dose: command.dose,
        beverage_mass: f.beverage_mass,
        target_dose: f.target_dose,
        target_beverage_mass: f.target_beverage_mass,
        shot_time: f.shot_time,
        preinfusion_time: f.preinfusion_time,
        temp_setpoint: f.temp_setpoint,
        temp_measured: f.temp_measured,
        tds: f.tds,
        extraction_yield: f.extraction_yield,
        profile: f.profile,
        stop_reason: f.stop_reason,
        notes: f.notes,
        enjoyment: f.enjoyment,
        sensory,
        created_at: f.created_at.map(|s| parse_created_at(&s)).transpose()?,
    };
    print_json(&client.shots().create(&payload).await?)
}

#[derive(Debug, Args)]
pub struct UpdateShotCommand {
    #[arg(long)]
    pub id: i64,
    #[arg(long)]
    pub bag_id: Option<i64>,
    #[arg(long)]
    pub grinder_id: Option<i64>,
    #[arg(long)]
    pub machine_id: Option<i64>,
    #[arg(long)]
    pub dose: Option<f64>,
    /// Sensory flags replace all sensory feedback on the shot.
    #[command(flatten)]
    pub fields: ShotFields,
}

pub async fn update_shot(client: &BrewlogClient, command: UpdateShotCommand) -> Result<()> {
    let f = command.fields;
    let sensory = Some(f.sensory()).filter(|s| !s.is_empty());
    let payload = UpdateShot {
        bag_id: command.bag_id.map(BagId::new),
        grinder_id: command.grinder_id.map(GearId::new),
        machine_id: command.machine_id.map(GearId::new),
        portafilter_id: f.portafilter_id.map(|id| Some(GearId::new(id))),
        basket_id: f.basket_id.map(|id| Some(GearId::new(id))),
        grind_setting: f.grind_setting.map(Some),
        dose: command.dose,
        beverage_mass: f.beverage_mass.map(Some),
        target_dose: f.target_dose.map(Some),
        target_beverage_mass: f.target_beverage_mass.map(Some),
        shot_time: f.shot_time.map(Some),
        preinfusion_time: f.preinfusion_time.map(Some),
        temp_setpoint: f.temp_setpoint.map(Some),
        temp_measured: f.temp_measured.map(Some),
        tds: f.tds.map(Some),
        extraction_yield: f.extraction_yield.map(Some),
        profile: f.profile.map(Some),
        stop_reason: f.stop_reason.map(Some),
        notes: f.notes.map(Some),
        enjoyment: f.enjoyment.map(Some),
        sensory,
        created_at: f.created_at.map(|s| parse_created_at(&s)).transpose()?,
    };
    let shot = client
        .shots()
        .update(ShotId::new(command.id), &payload)
        .await?;
    print_json(&shot)
}

define_get_command!(GetShotCommand, get_shot, ShotId, shots);
define_delete_command!(DeleteShotCommand, delete_shot, ShotId, shots, "shot");
