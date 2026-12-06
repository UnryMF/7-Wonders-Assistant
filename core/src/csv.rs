//! CSV export of game history: one row per player per game.

use crate::data::{Category, Lang, Wonder};
use crate::date::format_datetime;
use crate::model::{Game, GameStatus};

fn field(value: &str, sep: char) -> String {
    if value.contains(sep) || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn header(lang: Lang) -> Vec<String> {
    let fixed: [&str; 9] = match lang {
        Lang::Pl => ["ID gry", "Data", "Edycja", "Dodatki", "Status", "Miejsce przy stole", "Gracz", "Plansza", "Strona"],
        Lang::En => ["Game ID", "Date", "Edition", "Expansions", "Status", "Seat", "Player", "Wonder board", "Side"],
    };
    let tail: [&str; 3] = match lang {
        Lang::Pl => ["Monety", "Suma", "Miejsce"],
        Lang::En => ["Coins", "Total", "Place"],
    };
    fixed
        .iter()
        .map(|s| s.to_string())
        .chain(Category::ALL.iter().map(|c| c.name(lang).to_string()))
        .chain(tail.iter().map(|s| s.to_string()))
        .collect()
}

/// Export games as CSV. `offset_minutes` is the local UTC offset used for dates.
/// The output starts with a UTF-8 BOM so Excel detects the encoding.
pub fn export(games: &[&Game], lang: Lang, sep: char, offset_minutes: i32) -> String {
    let sep_s = sep.to_string();
    let mut out = String::from("\u{feff}");
    out.push_str(&header(lang).iter().map(|h| field(h, sep)).collect::<Vec<_>>().join(&sep_s));
    out.push_str("\r\n");

    for game in games {
        let cats = game.categories();
        let places: Vec<usize> = {
            let mut p = vec![0; game.seats.len()];
            for s in game.standings() {
                p[s.seat] = s.place;
            }
            p
        };
        let packs = game.packs.iter().map(|p| p.name(lang)).collect::<Vec<_>>().join(", ");
        let status = match (game.status, lang) {
            (GameStatus::Finished, Lang::Pl) => "zakończona",
            (GameStatus::Finished, Lang::En) => "finished",
            (GameStatus::InProgress, Lang::Pl) => "w trakcie",
            (GameStatus::InProgress, Lang::En) => "in progress",
        };
        for (i, seat) in game.seats.iter().enumerate() {
            let score = game.score(i);
            let wonder = Wonder::by_id(&seat.wonder).map(|w| w.name(lang)).unwrap_or(&seat.wonder);
            let mut row: Vec<String> = vec![
                game.id.clone(),
                format_datetime(game.created_at, offset_minutes),
                game.edition.short().to_string(),
                packs.clone(),
                status.to_string(),
                (i + 1).to_string(),
                seat.name.clone(),
                wonder.to_string(),
                seat.side.label().to_string(),
            ];
            for cat in Category::ALL {
                row.push(if cats.contains(&cat) { score.points(cat).to_string() } else { String::new() });
            }
            row.push(score.coins().to_string());
            row.push(score.total(&cats).to_string());
            row.push(if game.status == GameStatus::Finished { places[i].to_string() } else { String::new() });
            out.push_str(&row.iter().map(|f| field(f, sep)).collect::<Vec<_>>().join(&sep_s));
            out.push_str("\r\n");
        }
    }
    out
}

/// File name like `7wonders-2026-12-06.csv`.
pub fn file_name(now_ms: i64, offset_minutes: i32) -> String {
    let stamp = format_datetime(now_ms, offset_minutes).replace([' ', ':'], "-");
    format!("7wonders-{stamp}.csv")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Edition, Pack};
    use crate::model::{Seat, Side, SideMode};

    #[test]
    fn exports_rows_and_escapes() {
        let seats = vec![
            Seat { name: "Kowalski; Jan".into(), wonder: "giza".into(), side: Side::B },
            Seat { name: "Ala \"As\"".into(), wonder: "rhodes".into(), side: Side::A },
        ];
        let mut g = Game::new("g1".into(), 0, Edition::Second, vec![Pack::Cities], SideMode::Random, seats);
        g.score_mut(0).set(Category::Treasury, Some(7));
        g.score_mut(0).set(Category::Debt, Some(2));
        g.score_mut(1).set(Category::Military, Some(5));
        g.status = GameStatus::Finished;
        let csv = export(&[&g], Lang::Pl, ';', 0);
        let lines: Vec<&str> = csv.trim_start_matches('\u{feff}').lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[1].starts_with("g1;1970-01-01 00:00;2;Cities;zakończona;1;\"Kowalski; Jan\";Giza;B;"));
        assert!(lines[2].contains("\"Ala \"\"As\"\"\""));
        // Player 2 wins with 5 vs 2-2=0 and has place 1.
        assert!(lines[2].ends_with(";0;5;1"));
        assert!(lines[1].ends_with(";7;0;2"));
        // Leaders column is empty because Leaders was not played.
        let cols = lines[1].split(';').count();
        assert!(cols >= 9 + Category::ALL.len() + 3);
    }

    #[test]
    fn file_name_is_safe() {
        assert_eq!(file_name(0, 0), "7wonders-1970-01-01-00-00.csv");
    }
}
