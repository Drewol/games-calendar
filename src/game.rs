// Example code that deserializes and serializes the model.
// extern crate serde;
// #[macro_use]
// extern crate serde_derive;
// extern crate serde_json;
//
// use generated_module::Games;
//
// fn main() {
//     let json = r#"{"answer": 42}"#;
//     let model: Games = serde_json::from_str(&json).unwrap();
// }

use serde::{Serialize, Deserialize};

pub type Games = Vec<Game>;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    #[serde(rename = "masterGameID")]
    pub(crate) master_game_id: String,
    pub(crate) year: i64,
    pub(crate) game_name: String,
    pub(crate) estimated_release_date: String,
    pub(crate) minimum_release_date: String,
    pub(crate) maximum_release_date: String,
    pub(crate) early_access_release_date: Option<String>,
    pub(crate) international_release_date: Option<String>,
    pub(crate) announcement_date: Option<String>,
    pub(crate) release_date: Option<String>,
    pub(crate) is_released: bool,
    pub(crate) releasing_today: bool,
    pub(crate) will_release: bool,
    pub(crate) delay_contention: bool,
    pub(crate) show_note: bool,
    pub(crate) critic_score: Option<f64>,
    pub(crate) fantasy_points: Option<f64>,
    pub(crate) averaged_score: bool,
    pub(crate) notes: String,
    #[serde(rename = "openCriticID")]
    pub(crate) open_critic_id: Option<i64>,
    pub(crate) open_critic_slug: Option<String>,
    pub(crate) gg_token: Option<String>,
    pub(crate) gg_slug: Option<String>,
    pub(crate) sub_games: Vec<Option<serde_json::Value>>,
    pub(crate) tags: Vec<Tag>,
    pub(crate) readable_tags: Vec<ReadableTag>,
    pub(crate) boxart_file_name: Option<String>,
    pub(crate) gg_cover_art_file_name: Option<String>,
    pub(crate) added_timestamp: String,
    #[serde(rename = "syncWithExternalAPIs")]
    pub(crate) sync_with_external_ap_is: bool,
    pub(crate) use_simple_eligibility: bool,
    pub(crate) percent_standard_game: f64,
    pub(crate) percent_counter_pick: f64,
    pub(crate) eligible_percent_standard_game: f64,
    pub(crate) adjusted_percent_counter_pick: Option<f64>,
    pub(crate) average_draft_position: Option<f64>,
    pub(crate) hype_factor: f64,
    pub(crate) date_adjusted_hype_factor: f64,
    pub(crate) peak_hype_factor: f64,
    pub(crate) projected_fantasy_points: f64,
    pub(crate) projected_or_real_fantasy_points: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ReadableTag {
    Cancelled,
    #[serde(rename = "Currently in Early Access")]
    CurrentlyInEarlyAccess,
    #[serde(rename = "Director's Cut")]
    DirectorSCut,
    #[serde(rename = "Expansion Pack")]
    ExpansionPack,
    #[serde(rename = "Free to Play")]
    FreeToPlay,
    #[serde(rename = "New Game")]
    NewGame,
    #[serde(rename = "New Gaming Franchise")]
    NewGamingFranchise,
    #[serde(rename = "Partial Remake")]
    PartialRemake,
    #[serde(rename = "Planned for Early Access")]
    PlannedForEarlyAccess,
    Port,
    Reimagining,
    #[serde(rename = "Released Internationally")]
    ReleasedInternationally,
    Remake,
    Remaster,
    #[serde(rename = "Unannounced Game")]
    UnannouncedGame,
    #[serde(rename = "Virtual Reality")]
    VirtualReality,
    #[serde(rename = "Will Release Internationally First")]
    WillReleaseInternationallyFirst,
    #[serde(rename = "Yearly Installment")]
    YearlyInstallment,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Tag {
    Cancelled,
    #[serde(rename = "CurrentlyInEarlyAccess")]
    CurrentlyInEarlyAccess,
    #[serde(rename = "DirectorsCut")]
    DirectorsCut,
    #[serde(rename = "ExpansionPack")]
    ExpansionPack,
    #[serde(rename = "FreeToPlay")]
    FreeToPlay,
    #[serde(rename = "NewGame")]
    NewGame,
    #[serde(rename = "NewGamingFranchise")]
    NewGamingFranchise,
    #[serde(rename = "PartialRemake")]
    PartialRemake,
    #[serde(rename = "PlannedForEarlyAccess")]
    PlannedForEarlyAccess,
    Port,
    Reimagining,
    #[serde(rename = "ReleasedInternationally")]
    ReleasedInternationally,
    Remake,
    Remaster,
    #[serde(rename = "UnannouncedGame")]
    UnannouncedGame,
    #[serde(rename = "VirtualReality")]
    VirtualReality,
    #[serde(rename = "WillReleaseInternationallyFirst")]
    WillReleaseInternationallyFirst,
    #[serde(rename = "YearlyInstallment")]
    YearlyInstallment,
}
