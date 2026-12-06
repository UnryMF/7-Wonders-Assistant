//! Persistent data: games, scores, settings. Stored as JSON on the device.
//!
//! Every field has a serde default so files written by older versions of the
//! app keep loading after new fields are added.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::data::{Category, Edition, Lang, Pack};
use crate::scoring;

pub const DATA_VERSION: u32 = 1;
const MAX_KNOWN_PLAYERS: usize = 40;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    #[default]
    A,
    B,
}

impl Side {
    pub fn flip(self) -> Side {
        match self {
            Side::A => Side::B,
            Side::B => Side::A,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Side::A => "A",
            Side::B => "B",
        }
    }
}

/// How wonder sides are chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SideMode {
    OnlyA,
    OnlyB,
    /// Each player gets a random side.
    #[default]
    Random,
    /// One random side for the whole table.
    RandomSame,
}

impl SideMode {
    pub const ALL: [SideMode; 4] = [SideMode::Random, SideMode::RandomSame, SideMode::OnlyA, SideMode::OnlyB];

    pub fn name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (SideMode::OnlyA, Lang::Pl) => "Tylko A",
            (SideMode::OnlyA, Lang::En) => "A only",
            (SideMode::OnlyB, Lang::Pl) => "Tylko B",
            (SideMode::OnlyB, Lang::En) => "B only",
            (SideMode::Random, Lang::Pl) => "Losowo",
            (SideMode::Random, Lang::En) => "Random",
            (SideMode::RandomSame, Lang::Pl) => "Losowo, wspólna",
            (SideMode::RandomSame, Lang::En) => "Random, shared",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Seat {
    pub name: String,
    pub wonder: String,
    #[serde(default)]
    pub side: Side,
}

/// Raw values typed into the score pad for one player. For `Treasury` the
/// value is a coin count and for `Debt` a number of debt tokens; every other
/// category holds points.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PlayerScore {
    #[serde(default)]
    pub values: BTreeMap<Category, i32>,
}

impl PlayerScore {
    pub fn raw(&self, cat: Category) -> i32 {
        self.values.get(&cat).copied().unwrap_or(0)
    }

    pub fn has(&self, cat: Category) -> bool {
        self.values.contains_key(&cat)
    }

    pub fn set(&mut self, cat: Category, value: Option<i32>) {
        match value {
            Some(v) => {
                self.values.insert(cat, v);
            }
            None => {
                self.values.remove(&cat);
            }
        }
    }

    pub fn points(&self, cat: Category) -> i32 {
        scoring::points(cat, self.raw(cat))
    }

    pub fn total(&self, cats: &[Category]) -> i32 {
        cats.iter().map(|c| self.points(*c)).sum()
    }

    pub fn coins(&self) -> i32 {
        self.raw(Category::Treasury)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameStatus {
    #[default]
    InProgress,
    Finished,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    /// Unix time in milliseconds.
    pub created_at: i64,
    #[serde(default)]
    pub finished_at: Option<i64>,
    #[serde(default)]
    pub edition: Edition,
    #[serde(default)]
    pub packs: Vec<Pack>,
    #[serde(default)]
    pub side_mode: SideMode,
    /// Players in seating order (clockwise).
    pub seats: Vec<Seat>,
    /// One entry per seat, same order as `seats`.
    #[serde(default)]
    pub scores: Vec<PlayerScore>,
    #[serde(default)]
    pub status: GameStatus,
    #[serde(default)]
    pub note: String,
}

/// A player's place in the final ranking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    pub seat: usize,
    pub total: i32,
    pub coins: i32,
    /// 1-based; tied players share a place.
    pub place: usize,
}

impl Game {
    pub fn new(id: String, created_at: i64, edition: Edition, packs: Vec<Pack>, side_mode: SideMode, seats: Vec<Seat>) -> Self {
        let scores = vec![PlayerScore::default(); seats.len()];
        Game { id, created_at, finished_at: None, edition, packs, side_mode, seats, scores, status: GameStatus::InProgress, note: String::new() }
    }

    pub fn categories(&self) -> Vec<Category> {
        Category::for_packs(&self.packs)
    }

    pub fn score(&self, seat: usize) -> PlayerScore {
        self.scores.get(seat).cloned().unwrap_or_default()
    }

    pub fn score_mut(&mut self, seat: usize) -> &mut PlayerScore {
        if self.scores.len() < self.seats.len() {
            self.scores.resize(self.seats.len(), PlayerScore::default());
        }
        &mut self.scores[seat]
    }

    pub fn total(&self, seat: usize) -> i32 {
        self.score(seat).total(&self.categories())
    }

    /// Ranking by total points; ties are broken by coins (official rule).
    /// Players equal on both share a place.
    pub fn standings(&self) -> Vec<Standing> {
        let mut rows: Vec<Standing> = (0..self.seats.len())
            .map(|i| Standing { seat: i, total: self.total(i), coins: self.score(i).coins(), place: 0 })
            .collect();
        rows.sort_by(|a, b| b.total.cmp(&a.total).then(b.coins.cmp(&a.coins)).then(a.seat.cmp(&b.seat)));
        for i in 0..rows.len() {
            rows[i].place = if i > 0 && rows[i].total == rows[i - 1].total && rows[i].coins == rows[i - 1].coins {
                rows[i - 1].place
            } else {
                i + 1
            };
        }
        rows
    }

    pub fn winners(&self) -> Vec<String> {
        self.standings().iter().filter(|s| s.place == 1).map(|s| self.seats[s.seat].name.clone()).collect()
    }

    /// Fraction of score cells filled in, 0.0–1.0.
    pub fn completion(&self) -> f32 {
        let cats = self.categories();
        let cells = cats.len() * self.seats.len();
        if cells == 0 {
            return 0.0;
        }
        let filled: usize = (0..self.seats.len()).map(|i| cats.iter().filter(|c| self.score(i).has(**c)).count()).sum();
        filled as f32 / cells as f32
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub lang: Lang,
    /// Field separator for CSV export. `;` opens cleanly in Excel with
    /// Polish regional settings; `,` is the international default.
    #[serde(default = "default_sep")]
    pub csv_separator: char,
}

fn default_sep() -> char {
    ';'
}

impl Default for Settings {
    fn default() -> Self {
        Settings { lang: Lang::Pl, csv_separator: default_sep() }
    }
}

/// The last setup used, offered again for the next game.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SetupPrefs {
    #[serde(default)]
    pub edition: Edition,
    #[serde(default)]
    pub packs: Vec<Pack>,
    #[serde(default)]
    pub side_mode: SideMode,
    #[serde(default)]
    pub excluded_wonders: Vec<String>,
    #[serde(default)]
    pub last_players: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppData {
    #[serde(default = "data_version")]
    pub version: u32,
    #[serde(default)]
    pub settings: Settings,
    /// Names used before, most recent first.
    #[serde(default)]
    pub known_players: Vec<String>,
    /// Newest first.
    #[serde(default)]
    pub games: Vec<Game>,
    #[serde(default)]
    pub setup: SetupPrefs,
}

fn data_version() -> u32 {
    DATA_VERSION
}

impl Default for AppData {
    fn default() -> Self {
        AppData { version: DATA_VERSION, settings: Settings::default(), known_players: vec![], games: vec![], setup: SetupPrefs::default() }
    }
}

impl AppData {
    pub fn remember_players(&mut self, names: &[String]) {
        for name in names.iter().rev() {
            self.known_players.retain(|n| !n.eq_ignore_ascii_case(name));
            self.known_players.insert(0, name.clone());
        }
        self.known_players.truncate(MAX_KNOWN_PLAYERS);
    }

    pub fn forget_player(&mut self, name: &str) {
        self.known_players.retain(|n| n != name);
    }

    pub fn game(&self, id: &str) -> Option<&Game> {
        self.games.iter().find(|g| g.id == id)
    }

    pub fn game_mut(&mut self, id: &str) -> Option<&mut Game> {
        self.games.iter_mut().find(|g| g.id == id)
    }

    /// Insert or replace a game, keeping newest first.
    pub fn upsert_game(&mut self, game: Game) {
        if let Some(g) = self.game_mut(&game.id) {
            *g = game;
        } else {
            self.games.insert(0, game);
        }
        self.games.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    }

    pub fn delete_game(&mut self, id: &str) {
        self.games.retain(|g| g.id != id);
    }

    pub fn finished_games(&self) -> impl Iterator<Item = &Game> {
        self.games.iter().filter(|g| g.status == GameStatus::Finished)
    }

    pub fn from_json(s: &str) -> Result<AppData, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("AppData always serializes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(scores: &[(i32, i32)]) -> Game {
        let seats = (0..scores.len()).map(|i| Seat { name: format!("P{i}"), wonder: "giza".into(), side: Side::A }).collect();
        let mut g = Game::new("g".into(), 0, Edition::Second, vec![], SideMode::Random, seats);
        for (i, (wonder, coins)) in scores.iter().enumerate() {
            g.score_mut(i).set(Category::Wonder, Some(*wonder));
            g.score_mut(i).set(Category::Treasury, Some(*coins));
        }
        g
    }

    #[test]
    fn standings_tiebreak_on_coins() {
        // P0: 10+2=12 (6 coins), P1: 11+1=12 (3 coins), P2: 12+0=12 (2 coins)
        let g = game(&[(10, 6), (11, 3), (12, 2)]);
        let s = g.standings();
        assert_eq!(s.iter().map(|r| r.seat).collect::<Vec<_>>(), vec![0, 1, 2]);
        assert_eq!(s.iter().map(|r| r.place).collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn shared_place_on_full_tie() {
        let g = game(&[(10, 3), (10, 3), (5, 0)]);
        let places: Vec<_> = g.standings().iter().map(|r| r.place).collect();
        assert_eq!(places, vec![1, 1, 3]);
        assert_eq!(g.winners(), vec!["P0".to_string(), "P1".to_string()]);
    }

    #[test]
    fn json_roundtrip_and_old_files_load() {
        let mut data = AppData::default();
        data.upsert_game(game(&[(3, 9)]));
        let json = serde_json::to_string(&data).unwrap();
        let back: AppData = serde_json::from_str(&json).unwrap();
        assert_eq!(back, data);
        // A minimal file (e.g. from an older version) still loads.
        let old: AppData = serde_json::from_str(r#"{"games":[{"id":"x","created_at":1,"seats":[]}]}"#).unwrap();
        assert_eq!(old.games.len(), 1);
        assert_eq!(old.settings.csv_separator, ';');
    }

    #[test]
    fn remember_players_dedups_and_orders() {
        let mut d = AppData::default();
        d.remember_players(&["Ala".into(), "Ola".into()]);
        d.remember_players(&["ola".into(), "Ewa".into()]);
        assert_eq!(d.known_players, vec!["ola", "Ewa", "Ala"]);
    }
}
