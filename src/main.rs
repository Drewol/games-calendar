use chrono::Datelike;

use crate::game::Games;

mod game;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let current_year = chrono::Utc::now().year();
    let data: Games = reqwest::get(format!(
        "https://www.fantasycritic.games/api/game/MasterGameYear/{current_year}"
    ))
    .await?
    .json()
    .await?;
    let dtstamp = format!("{}", chrono::Utc::now().format("%Y%m%dT%H%M%SZ"));
    let id = uuid::Uuid::new_v4();
    let mut cal = ics::ICalendar::new(
        format!("{}", id.as_hyphenated()),
        format!("-//kson.dev//FantasyCritic.games {current_year} Calendar//EN"),
    );
    cal.push(ics::properties::Name::new(format!(
        "FantasyCritic.games {current_year} Calendar"
    )));
    cal.push(ics::properties::Version::new("2.0"));
    for ele in data
        .iter()
        .filter(|g| g.release_date.is_some())
        .filter(|g| g.hype_factor > 10.0)
        .map(|g| {
            let mut e = ics::Event::new(g.master_game_id.clone(), dtstamp.clone());
            let date = g.release_date.clone().unwrap().replace('-', "");
            e.push(ics::properties::DtStart::new(date.clone()));
            e.push(ics::properties::DtEnd::new(date));
            e.push(ics::properties::Summary::new(g.game_name.clone()));
            if let Some(gg_token) = g.gg_token.clone() {
                e.push(ics::properties::URL::new(format!(
                    "https://ggapp.io/games/{}",
                    gg_token
                )));
            }
            e
        })
    {
        cal.add_event(ele);
    }

    cal.save_file("games.ics")?;
    Ok(())
}
