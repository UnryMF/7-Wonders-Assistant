//! Static game content: editions, expansions, wonder boards and scoring categories.
//!
//! Sources: the publisher's rulebooks (Repos Production / Asmodee) for the
//! base game and the Leaders, Cities, Armada and Edifice expansions, plus
//! BoardGameGeek entries for the first-edition Wonder Pack, Babel and promos.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    #[default]
    Pl,
    En,
}

/// Printed edition of the base game. Expansions are not cross-compatible
/// between editions (except Edifice), and Abu Simbel moved from the Wonder
/// Pack (1st edition) into Leaders (2nd edition).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edition {
    First,
    #[default]
    Second,
}

impl Edition {
    pub const ALL: [Edition; 2] = [Edition::Second, Edition::First];

    pub fn name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Edition::First, Lang::Pl) => "1. edycja (2010)",
            (Edition::First, Lang::En) => "1st edition (2010)",
            (Edition::Second, Lang::Pl) => "2. edycja (2020)",
            (Edition::Second, Lang::En) => "2nd edition (2020)",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Edition::First => "1",
            Edition::Second => "2",
        }
    }
}

/// An expansion or promo that can be added to a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Pack {
    Leaders,
    Cities,
    WonderPack,
    Babel,
    Armada,
    Edifice,
    PromoMannekenPis,
    PromoCatan,
}

impl Pack {
    pub const ALL: [Pack; 8] = [
        Pack::Leaders,
        Pack::Cities,
        Pack::Armada,
        Pack::Edifice,
        Pack::WonderPack,
        Pack::Babel,
        Pack::PromoMannekenPis,
        Pack::PromoCatan,
    ];

    /// Packs published for the given edition, in display order.
    pub fn for_edition(edition: Edition) -> Vec<Pack> {
        Pack::ALL.into_iter().filter(|p| p.editions().contains(&edition)).collect()
    }

    pub fn editions(self) -> &'static [Edition] {
        use Edition::*;
        match self {
            Pack::Leaders | Pack::Cities | Pack::Armada | Pack::Edifice => &[First, Second],
            Pack::WonderPack | Pack::Babel | Pack::PromoMannekenPis | Pack::PromoCatan => &[First],
        }
    }

    pub fn is_promo(self) -> bool {
        matches!(self, Pack::PromoMannekenPis | Pack::PromoCatan)
    }

    pub fn key(self) -> &'static str {
        match self {
            Pack::Leaders => "leaders",
            Pack::Cities => "cities",
            Pack::WonderPack => "wonder_pack",
            Pack::Babel => "babel",
            Pack::Armada => "armada",
            Pack::Edifice => "edifice",
            Pack::PromoMannekenPis => "promo_manneken_pis",
            Pack::PromoCatan => "promo_catan",
        }
    }

    pub fn name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Pack::Leaders, _) => "Leaders",
            (Pack::Cities, _) => "Cities",
            (Pack::WonderPack, _) => "Wonder Pack",
            (Pack::Babel, _) => "Babel",
            (Pack::Armada, _) => "Armada",
            (Pack::Edifice, _) => "Edifice",
            (Pack::PromoMannekenPis, Lang::Pl) => "Promo: Manneken Pis",
            (Pack::PromoMannekenPis, Lang::En) => "Promo: Manneken Pis",
            (Pack::PromoCatan, Lang::Pl) => "Promo: Catan",
            (Pack::PromoCatan, Lang::En) => "Promo: Catan",
        }
    }

    pub fn year(self, edition: Edition) -> Option<&'static str> {
        Some(match (self, edition) {
            (Pack::Leaders, Edition::First) => "2011",
            (Pack::Cities, Edition::First) => "2012",
            (Pack::Leaders, Edition::Second) | (Pack::Cities, Edition::Second) => "2021",
            (Pack::WonderPack, _) => "2013",
            (Pack::Babel, _) => "2014",
            (Pack::Armada, Edition::First) => "2018",
            (Pack::Armada, Edition::Second) => return None,
            (Pack::Edifice, _) => "2023",
            (Pack::PromoMannekenPis, _) => "2010",
            (Pack::PromoCatan, _) => "2011",
        })
    }

    pub fn description(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Pack::Leaders, Lang::Pl) => "Białe karty przywódców wybierane przed erą. Nowe cuda.",
            (Pack::Leaders, Lang::En) => "White leader cards drafted before each age. New wonders.",
            (Pack::Cities, Lang::Pl) => "Czarne karty miast, długi i dyplomacja. Do 8 graczy.",
            (Pack::Cities, Lang::En) => "Black city cards, debt and diplomacy. Up to 8 players.",
            (Pack::WonderPack, Lang::Pl) => "Cztery dodatkowe plansze cudów.",
            (Pack::WonderPack, Lang::En) => "Four extra wonder boards.",
            (Pack::Babel, Lang::Pl) => "Wieża Babel i Wielkie Projekty. Bez nowych cudów.",
            (Pack::Babel, Lang::En) => "Tower of Babel and Great Projects. No new wonders.",
            (Pack::Armada, Lang::Pl) => "Stocznie, floty, konflikty morskie i wyspy.",
            (Pack::Armada, Lang::En) => "Shipyards, fleets, naval conflicts and islands.",
            (Pack::Edifice, Lang::Pl) => "Wspólne projekty w każdej erze: nagrody lub kary.",
            (Pack::Edifice, Lang::En) => "Shared projects each age: rewards or penalties.",
            (Pack::PromoMannekenPis, Lang::Pl) => "Promocyjna plansza cudu (Essen 2010).",
            (Pack::PromoMannekenPis, Lang::En) => "Promotional wonder board (Essen 2010).",
            (Pack::PromoCatan, Lang::Pl) => "Promocyjna plansza cudu Catan.",
            (Pack::PromoCatan, Lang::En) => "Promotional Catan wonder board.",
        }
    }
}

/// A wonder board. Every board has an A and a B side.
#[derive(Debug)]
pub struct Wonder {
    pub id: &'static str,
    pub name_pl: &'static str,
    pub name_en: &'static str,
    pub monument_pl: &'static str,
    pub monument_en: &'static str,
    /// Where the board comes from in each edition. Empty = base game.
    pub sources: &'static [(Edition, Pack)],
    /// Packs that must be in play for the board to be usable.
    pub requires: &'static [Pack],
    /// Accent colour used by the UI (CSS colour).
    pub color: &'static str,
}

impl Wonder {
    pub fn name(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Pl => self.name_pl,
            Lang::En => self.name_en,
        }
    }

    pub fn monument(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Pl => self.monument_pl,
            Lang::En => self.monument_en,
        }
    }

    pub fn is_base(&self) -> bool {
        self.sources.is_empty()
    }

    /// The pack the board comes from in this edition (None = base game).
    pub fn source_in(&self, edition: Edition) -> Option<Pack> {
        self.sources.iter().find(|(e, _)| *e == edition).map(|(_, p)| *p)
    }

    /// Whether the board can be used in a game with this edition and packs.
    pub fn available(&self, edition: Edition, packs: &[Pack]) -> bool {
        let from_ok = self.is_base()
            || self.sources.iter().any(|(e, p)| *e == edition && packs.contains(p));
        from_ok && self.requires.iter().all(|r| packs.contains(r))
    }

    pub fn by_id(id: &str) -> Option<&'static Wonder> {
        WONDERS.iter().find(|w| w.id == id)
    }
}

use Edition::{First, Second};

pub static WONDERS: &[Wonder] = &[
    Wonder {
        id: "alexandria",
        name_pl: "Aleksandria",
        name_en: "Alexandria",
        monument_pl: "Latarnia Morska",
        monument_en: "The Lighthouse",
        sources: &[],
        requires: &[],
        color: "#4f8fc0",
    },
    Wonder {
        id: "babylon",
        name_pl: "Babilon",
        name_en: "Babylon",
        monument_pl: "Wiszące Ogrody",
        monument_en: "The Hanging Gardens",
        sources: &[],
        requires: &[],
        color: "#5fa36a",
    },
    Wonder {
        id: "ephesus",
        name_pl: "Efez",
        name_en: "Ephesus",
        monument_pl: "Świątynia Artemidy",
        monument_en: "The Temple of Artemis",
        sources: &[],
        requires: &[],
        color: "#c9a14a",
    },
    Wonder {
        id: "giza",
        name_pl: "Giza",
        name_en: "Giza",
        monument_pl: "Wielka Piramida",
        monument_en: "The Great Pyramid",
        sources: &[],
        requires: &[],
        color: "#d4a55a",
    },
    Wonder {
        id: "halicarnassus",
        name_pl: "Halikarnas",
        name_en: "Halicarnassus",
        monument_pl: "Mauzoleum",
        monument_en: "The Mausoleum",
        sources: &[],
        requires: &[],
        color: "#8a6fb0",
    },
    Wonder {
        id: "olympia",
        name_pl: "Olimpia",
        name_en: "Olympia",
        monument_pl: "Posąg Zeusa",
        monument_en: "The Statue of Zeus",
        sources: &[],
        requires: &[],
        color: "#b8b8c8",
    },
    Wonder {
        id: "rhodes",
        name_pl: "Rodos",
        name_en: "Rhodes",
        monument_pl: "Kolos Rodyjski",
        monument_en: "The Colossus",
        sources: &[],
        requires: &[],
        color: "#c0603f",
    },
    Wonder {
        id: "roma",
        name_pl: "Rzym",
        name_en: "Roma",
        monument_pl: "Koloseum",
        monument_en: "The Colosseum",
        sources: &[(First, Pack::Leaders), (Second, Pack::Leaders)],
        requires: &[Pack::Leaders],
        color: "#b04a4a",
    },
    Wonder {
        id: "abu_simbel",
        name_pl: "Abu Simbel",
        name_en: "Abu Simbel",
        monument_pl: "Wielka Świątynia",
        monument_en: "The Great Temple",
        sources: &[(First, Pack::WonderPack), (Second, Pack::Leaders)],
        requires: &[Pack::Leaders],
        color: "#d98e3a",
    },
    Wonder {
        id: "petra",
        name_pl: "Petra",
        name_en: "Petra",
        monument_pl: "Al-Khazneh",
        monument_en: "Al Khazneh",
        sources: &[(First, Pack::Cities), (Second, Pack::Cities)],
        requires: &[Pack::Cities],
        color: "#c2735a",
    },
    Wonder {
        id: "byzantium",
        name_pl: "Bizancjum",
        name_en: "Byzantium",
        monument_pl: "Hagia Sophia",
        monument_en: "Hagia Sophia",
        sources: &[(First, Pack::Cities), (Second, Pack::Cities)],
        requires: &[Pack::Cities],
        color: "#3f7f8f",
    },
    Wonder {
        id: "great_wall",
        name_pl: "Wielki Mur",
        name_en: "The Great Wall",
        monument_pl: "Chiny",
        monument_en: "China",
        sources: &[(First, Pack::WonderPack)],
        requires: &[],
        color: "#7d8f4f",
    },
    Wonder {
        id: "stonehenge",
        name_pl: "Stonehenge",
        name_en: "Stonehenge",
        monument_pl: "Krąg kamienny",
        monument_en: "Stone circle",
        sources: &[(First, Pack::WonderPack)],
        requires: &[],
        color: "#8c8c7a",
    },
    Wonder {
        id: "manneken_pis",
        name_pl: "Manneken Pis",
        name_en: "Manneken Pis",
        monument_pl: "Bruksela",
        monument_en: "Brussels",
        sources: &[(First, Pack::WonderPack), (First, Pack::PromoMannekenPis)],
        requires: &[],
        color: "#d9b84a",
    },
    Wonder {
        id: "siracusa",
        name_pl: "Syrakuzy",
        name_en: "Siracusa",
        monument_pl: "Armada",
        monument_en: "Armada",
        sources: &[(First, Pack::Armada), (Second, Pack::Armada)],
        requires: &[Pack::Armada],
        color: "#2f6fa0",
    },
    Wonder {
        id: "carthage",
        name_pl: "Kartagina",
        name_en: "Carthage",
        monument_pl: "Edifice",
        monument_en: "Edifice",
        sources: &[(First, Pack::Edifice), (Second, Pack::Edifice)],
        requires: &[],
        color: "#9a4f7a",
    },
    Wonder {
        id: "ur",
        name_pl: "Ur",
        name_en: "Ur",
        monument_pl: "Edifice",
        monument_en: "Edifice",
        sources: &[(First, Pack::Edifice), (Second, Pack::Edifice)],
        requires: &[Pack::Edifice],
        color: "#a8823c",
    },
    Wonder {
        id: "catan",
        name_pl: "Catan",
        name_en: "Catan",
        monument_pl: "Promo",
        monument_en: "Promo",
        sources: &[(First, Pack::PromoCatan)],
        requires: &[],
        color: "#c98a2e",
    },
];

/// Wonders usable with the given edition and packs, in catalogue order.
pub fn available_wonders(edition: Edition, packs: &[Pack]) -> Vec<&'static Wonder> {
    WONDERS.iter().filter(|w| w.available(edition, packs)).collect()
}

/// How a category's raw input turns into points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind {
    /// The value entered is the number of points (may be negative).
    Points,
    /// The value entered is a coin count; 3 coins = 1 point.
    Coins,
    /// The value entered is a number of debt tokens; each costs 1 point.
    Debt,
}

/// A row of the score pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Military,
    Naval,
    Treasury,
    Debt,
    Wonder,
    Civilian,
    Commercial,
    Guild,
    Science,
    Leaders,
    Cities,
    Islands,
    Edifice,
    Babel,
}

impl Category {
    pub const ALL: [Category; 14] = [
        Category::Military,
        Category::Naval,
        Category::Treasury,
        Category::Debt,
        Category::Wonder,
        Category::Civilian,
        Category::Commercial,
        Category::Guild,
        Category::Science,
        Category::Leaders,
        Category::Cities,
        Category::Islands,
        Category::Edifice,
        Category::Babel,
    ];

    /// The pack that adds this row to the score pad (None = base game).
    pub fn pack(self) -> Option<Pack> {
        match self {
            Category::Naval | Category::Islands => Some(Pack::Armada),
            Category::Debt | Category::Cities => Some(Pack::Cities),
            Category::Leaders => Some(Pack::Leaders),
            Category::Edifice => Some(Pack::Edifice),
            Category::Babel => Some(Pack::Babel),
            _ => None,
        }
    }

    /// Score-pad rows for a game with these packs, in pad order.
    pub fn for_packs(packs: &[Pack]) -> Vec<Category> {
        Category::ALL
            .into_iter()
            .filter(|c| c.pack().is_none_or(|p| packs.contains(&p)))
            .collect()
    }

    pub fn input(self) -> InputKind {
        match self {
            Category::Treasury => InputKind::Coins,
            Category::Debt => InputKind::Debt,
            _ => InputKind::Points,
        }
    }

    /// Whether negative values make sense for this row.
    pub fn allows_negative(self) -> bool {
        matches!(self, Category::Military | Category::Naval | Category::Edifice | Category::Babel)
    }

    pub fn key(self) -> &'static str {
        match self {
            Category::Military => "military",
            Category::Naval => "naval",
            Category::Treasury => "treasury",
            Category::Debt => "debt",
            Category::Wonder => "wonder",
            Category::Civilian => "civilian",
            Category::Commercial => "commercial",
            Category::Guild => "guild",
            Category::Science => "science",
            Category::Leaders => "leaders",
            Category::Cities => "cities",
            Category::Islands => "islands",
            Category::Edifice => "edifice",
            Category::Babel => "babel",
        }
    }

    pub fn name(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Category::Military, Lang::Pl) => "Militaria",
            (Category::Military, Lang::En) => "Military",
            (Category::Naval, Lang::Pl) => "Konflikty morskie",
            (Category::Naval, Lang::En) => "Naval conflicts",
            (Category::Treasury, Lang::Pl) => "Skarbiec",
            (Category::Treasury, Lang::En) => "Treasury",
            (Category::Debt, Lang::Pl) => "Długi",
            (Category::Debt, Lang::En) => "Debt",
            (Category::Wonder, Lang::Pl) => "Cud",
            (Category::Wonder, Lang::En) => "Wonder",
            (Category::Civilian, Lang::Pl) => "Cywilne",
            (Category::Civilian, Lang::En) => "Civilian",
            (Category::Commercial, Lang::Pl) => "Handlowe",
            (Category::Commercial, Lang::En) => "Commercial",
            (Category::Guild, Lang::Pl) => "Gildie",
            (Category::Guild, Lang::En) => "Guilds",
            (Category::Science, Lang::Pl) => "Nauka",
            (Category::Science, Lang::En) => "Science",
            (Category::Leaders, Lang::Pl) => "Przywódcy",
            (Category::Leaders, Lang::En) => "Leaders",
            (Category::Cities, Lang::Pl) => "Miasta",
            (Category::Cities, Lang::En) => "Cities",
            (Category::Islands, Lang::Pl) => "Flota i wyspy",
            (Category::Islands, Lang::En) => "Fleet & islands",
            (Category::Edifice, Lang::Pl) => "Edifice",
            (Category::Edifice, Lang::En) => "Edifice",
            (Category::Babel, Lang::Pl) => "Babel",
            (Category::Babel, Lang::En) => "Babel",
        }
    }

    pub fn hint(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Category::Military, Lang::Pl) => "Suma żetonów konfliktów (porażki = −1)",
            (Category::Military, Lang::En) => "Sum of conflict tokens (defeats = −1)",
            (Category::Naval, Lang::Pl) => "Żetony konfliktów morskich",
            (Category::Naval, Lang::En) => "Naval conflict tokens",
            (Category::Treasury, Lang::Pl) => "Wpisz liczbę monet: 3 monety = 1 pkt",
            (Category::Treasury, Lang::En) => "Enter coins: 3 coins = 1 point",
            (Category::Debt, Lang::Pl) => "Wpisz liczbę żetonów długu: każdy = −1 pkt",
            (Category::Debt, Lang::En) => "Enter debt tokens: each = −1 point",
            (Category::Wonder, Lang::Pl) => "Punkty z etapów cudu",
            (Category::Wonder, Lang::En) => "Points from wonder stages",
            (Category::Civilian, Lang::Pl) => "Niebieskie karty",
            (Category::Civilian, Lang::En) => "Blue cards",
            (Category::Commercial, Lang::Pl) => "Żółte karty",
            (Category::Commercial, Lang::En) => "Yellow cards",
            (Category::Guild, Lang::Pl) => "Fioletowe karty",
            (Category::Guild, Lang::En) => "Purple cards",
            (Category::Science, Lang::Pl) => "Zielone karty: użyj kalkulatora",
            (Category::Science, Lang::En) => "Green cards: use the calculator",
            (Category::Leaders, Lang::Pl) => "Białe karty przywódców",
            (Category::Leaders, Lang::En) => "White leader cards",
            (Category::Cities, Lang::Pl) => "Czarne karty miast",
            (Category::Cities, Lang::En) => "Black city cards",
            (Category::Islands, Lang::Pl) => "Niebieska flota i karty wysp",
            (Category::Islands, Lang::En) => "Blue fleet and island cards",
            (Category::Edifice, Lang::Pl) => "Nagrody i kary z projektów",
            (Category::Edifice, Lang::En) => "Project rewards and penalties",
            (Category::Babel, Lang::Pl) => "Wielkie Projekty i wieża",
            (Category::Babel, Lang::En) => "Great Projects and the tower",
        }
    }

    /// CSS colour matching the card colour in the game.
    pub fn color(self) -> &'static str {
        match self {
            Category::Military => "#d0453b",
            Category::Naval => "#2d6fa8",
            Category::Treasury => "#e8b730",
            Category::Debt => "#7a6a5a",
            Category::Wonder => "#b98a4e",
            Category::Civilian => "#3a7fd0",
            Category::Commercial => "#e3c23a",
            Category::Guild => "#8a55b8",
            Category::Science => "#3fa060",
            Category::Leaders => "#e9e4d8",
            Category::Cities => "#6b6b7e",
            Category::Islands => "#2fa3a3",
            Category::Edifice => "#b0703a",
            Category::Babel => "#c79a5d",
        }
    }

    /// Short symbol shown in tabs and headers.
    pub fn icon(self) -> &'static str {
        match self {
            Category::Military => "⚔",
            Category::Naval => "⚓",
            Category::Treasury => "◉",
            Category::Debt => "−",
            Category::Wonder => "▲",
            Category::Civilian => "🏛",
            Category::Commercial => "⚖",
            Category::Guild => "♜",
            Category::Science => "⚗",
            Category::Leaders => "♔",
            Category::Cities => "⌂",
            Category::Islands => "⛵",
            Category::Edifice => "⛫",
            Category::Babel => "☗",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_game_has_seven_wonders() {
        assert_eq!(available_wonders(Edition::Second, &[]).len(), 7);
        assert_eq!(available_wonders(Edition::First, &[]).len(), 7);
    }

    #[test]
    fn abu_simbel_depends_on_edition() {
        let abu = Wonder::by_id("abu_simbel").unwrap();
        assert!(abu.available(Edition::Second, &[Pack::Leaders]));
        // 1st edition: comes with the Wonder Pack and needs Leaders to play.
        assert!(!abu.available(Edition::First, &[Pack::Leaders]));
        assert!(!abu.available(Edition::First, &[Pack::WonderPack]));
        assert!(abu.available(Edition::First, &[Pack::WonderPack, Pack::Leaders]));
    }

    #[test]
    fn everything_in_first_edition() {
        let all = available_wonders(Edition::First, &Pack::for_edition(Edition::First));
        assert_eq!(all.len(), WONDERS.len());
    }

    #[test]
    fn second_edition_full_pool() {
        let all = available_wonders(Edition::Second, &Pack::for_edition(Edition::Second));
        // 7 base + Roma, Abu Simbel, Petra, Byzantium, Siracusa, Carthage, Ur
        assert_eq!(all.len(), 14);
    }

    #[test]
    fn unique_ids() {
        let mut ids: Vec<_> = WONDERS.iter().map(|w| w.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), WONDERS.len());
    }

    #[test]
    fn score_rows_follow_packs() {
        assert_eq!(Category::for_packs(&[]).len(), 7);
        let cities = Category::for_packs(&[Pack::Cities]);
        assert!(cities.contains(&Category::Debt) && cities.contains(&Category::Cities));
        assert!(!cities.contains(&Category::Leaders));
    }
}
