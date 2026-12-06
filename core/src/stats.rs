//! Statistics over finished games.

use crate::model::Game;

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerStat {
    pub name: String,
    pub games: u32,
    pub wins: u32,
    pub total_points: i64,
    pub best: i32,
}

impl PlayerStat {
    pub fn average(&self) -> f32 {
        if self.games == 0 {
            0.0
        } else {
            self.total_points as f32 / self.games as f32
        }
    }

    pub fn win_rate(&self) -> f32 {
        if self.games == 0 {
            0.0
        } else {
            self.wins as f32 / self.games as f32
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WonderStat {
    pub wonder: String,
    pub games: u32,
    pub wins: u32,
    pub total_points: i64,
}

impl WonderStat {
    pub fn average(&self) -> f32 {
        if self.games == 0 {
            0.0
        } else {
            self.total_points as f32 / self.games as f32
        }
    }
}

/// Per-player stats; names are matched case-insensitively. Sorted by wins,
/// then average score.
pub fn players<'a>(games: impl IntoIterator<Item = &'a Game>) -> Vec<PlayerStat> {
    let mut out: Vec<PlayerStat> = Vec::new();
    for g in games {
        for s in g.standings() {
            let name = g.seats[s.seat].name.trim();
            let idx = match out.iter().position(|p| p.name.to_lowercase() == name.to_lowercase()) {
                Some(i) => i,
                None => {
                    out.push(PlayerStat { name: name.to_string(), games: 0, wins: 0, total_points: 0, best: i32::MIN });
                    out.len() - 1
                }
            };
            let p = &mut out[idx];
            p.games += 1;
            p.wins += (s.place == 1) as u32;
            p.total_points += s.total as i64;
            p.best = p.best.max(s.total);
        }
    }
    out.sort_by(|a, b| b.wins.cmp(&a.wins).then(b.average().total_cmp(&a.average())));
    out
}

/// Per-wonder stats, sorted by win rate then games played.
pub fn wonders<'a>(games: impl IntoIterator<Item = &'a Game>) -> Vec<WonderStat> {
    let mut out: Vec<WonderStat> = Vec::new();
    for g in games {
        for s in g.standings() {
            let id = &g.seats[s.seat].wonder;
            let idx = match out.iter().position(|w| &w.wonder == id) {
                Some(i) => i,
                None => {
                    out.push(WonderStat { wonder: id.clone(), games: 0, wins: 0, total_points: 0 });
                    out.len() - 1
                }
            };
            let w = &mut out[idx];
            w.games += 1;
            w.wins += (s.place == 1) as u32;
            w.total_points += s.total as i64;
        }
    }
    out.sort_by(|a, b| {
        let ra = a.wins as f32 / a.games as f32;
        let rb = b.wins as f32 / b.games as f32;
        rb.total_cmp(&ra).then(b.games.cmp(&a.games))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Category, Edition};
    use crate::model::{Seat, Side, SideMode};

    fn game(rows: &[(&str, &str, i32)]) -> Game {
        let seats = rows.iter().map(|(n, w, _)| Seat { name: n.to_string(), wonder: w.to_string(), side: Side::A }).collect();
        let mut g = Game::new("g".into(), 0, Edition::Second, vec![], SideMode::Random, seats);
        for (i, (_, _, pts)) in rows.iter().enumerate() {
            g.score_mut(i).set(Category::Civilian, Some(*pts));
        }
        g
    }

    #[test]
    fn aggregates_players_and_wonders() {
        let g1 = game(&[("Ala", "giza", 50), ("Ola", "rhodes", 40)]);
        let g2 = game(&[("ala", "rhodes", 30), ("Ola", "giza", 60)]);
        let p = players([&g1, &g2]);
        assert_eq!(p.len(), 2);
        let ala = p.iter().find(|s| s.name == "Ala").unwrap();
        assert_eq!((ala.games, ala.wins, ala.best), (2, 1, 50));
        assert_eq!(ala.average(), 40.0);
        let w = wonders([&g1, &g2]);
        let giza = w.iter().find(|s| s.wonder == "giza").unwrap();
        assert_eq!((giza.games, giza.wins), (2, 2));
        assert_eq!(w[0].wonder, "giza");
    }
}
