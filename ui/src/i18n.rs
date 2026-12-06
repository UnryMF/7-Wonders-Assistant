//! UI strings in Polish and English. Placeholders like `{n}` are filled with [`fill`].

use wonders_core::Lang;

macro_rules! texts {
    ($($key:ident => $pl:expr, $en:expr;)*) => {
        pub struct T { $(pub $key: &'static str,)* }
        pub static PL: T = T { $($key: $pl,)* };
        pub static EN: T = T { $($key: $en,)* };
    };
}

texts! {
    app_title => "7 Wonders", "7 Wonders";
    app_subtitle => "Asystent rozgrywki", "Game assistant";
    next => "Dalej", "Next";
    cancel => "Anuluj", "Cancel";
    delete => "Usuń", "Delete";
    pts => "pkt", "pts";

    new_game => "Nowa gra", "New game";
    new_game_sub => "Gracze, dodatki, kolejność i cuda", "Players, expansions, seating and wonders";
    continue_game => "Wróć do gry", "Continue game";
    in_progress => "W toku", "In progress";
    recent_games => "Ostatnie gry", "Recent games";
    see_all => "Wszystkie", "See all";
    history => "Historia", "History";
    stats => "Statystyki", "Statistics";
    settings => "Ustawienia", "Settings";
    no_games => "Nie macie jeszcze żadnej rozgrywki. Czas zbudować pierwszy cud!", "No games yet. Time to build your first wonder!";
    winners => "Remis", "Tie";

    players_title => "Gracze", "Players";
    players_hint => "Od 3 do 7 graczy, z dodatkiem Cities do 8.", "3 to 7 players, up to 8 with Cities.";
    player_name_ph => "Imię gracza", "Player name";
    add => "Dodaj", "Add";
    recent_players => "Grali ostatnio", "Played recently";
    same_as_last => "Skład jak ostatnio", "Same as last time";
    duplicate_name => "Ten gracz już jest na liście", "This player is already on the list";
    too_many => "Maksymalnie 8 graczy", "8 players at most";
    min_players => "Dodaj co najmniej 2 graczy", "Add at least 2 players";

    packs_title => "Dodatki", "Expansions";
    edition => "Edycja gry", "Game edition";
    expansions => "Dodatki", "Expansions";
    promos => "Plansze promocyjne", "Promo boards";
    sides => "Strony plansz cudów", "Wonder board sides";
    wonder_pool => "Pula cudów", "Wonder pool";
    pool_hint => "Dotknij cudu, aby wykluczyć go z losowania.", "Tap a wonder to leave it out of the draw.";
    pool_count => "{n} w puli", "{n} in pool";
    not_enough_wonders => "Za mało cudów w puli: {n} graczy, {m} cudów", "Not enough wonders: {n} players, {m} wonders";
    warn_8 => "8 graczy wymaga dodatku Cities", "8 players requires Cities";
    warn_2 => "Gra dla 2 osób to wariant z 1. edycji", "2 players is a 1st-edition variant";
    no_new_wonders => "bez nowych cudów", "no new wonders";
    requires => "wymaga", "requires";

    order_title => "Kolejność", "Seating";
    order_hint => "Siedzicie zgodnie z ruchem wskazówek zegara. Przeciągnij za uchwyt, aby przesadzić gracza.", "Seats go clockwise. Drag the handle to move a player.";
    shuffle => "Losuj kolejność", "Shuffle seating";

    wonders_title => "Cuda", "Wonders";
    wonders_hint => "Zaznacz graczy, by wylosować tylko dla nich. Dotknij A/B, by zmienić stronę.", "Select players to re-draw only theirs. Tap A/B to flip the side.";
    reroll_all => "Losuj wszystkich", "Re-draw all";
    reroll_selected => "Losuj zaznaczonych ({n})", "Re-draw selected ({n})";
    select_all => "Zaznacz wszystkich", "Select all";
    select_none => "Odznacz", "Clear selection";
    start_game => "Zaczynamy!", "Start the game!";
    pick_wonder => "Wybierz cud", "Choose a wonder";
    taken_by => "ma: {name}", "taken by {name}";
    change => "Zmień", "Change";

    game_title => "Rozgrywka", "Game";
    table => "Przy stole", "At the table";
    enter_scores => "Podliczamy punkty", "Count the score";
    abandon => "Usuń grę", "Delete game";
    abandon_q => "Usunąć tę rozgrywkę? Tego nie da się cofnąć.", "Delete this game? This cannot be undone.";
    started_at => "Start: {t}", "Started {t}";

    score_title => "Punktacja", "Scoring";
    sheet => "Arkusz", "Sheet";
    categories => "Kategorie", "Categories";
    coins_pts => "= {n} pkt", "= {n} pts";
    science_calc => "Kalkulator nauki", "Science calculator";
    tablets => "Tabliczki", "Tablets";
    compasses => "Cyrkle", "Compasses";
    gears => "Koła zębate", "Gears";
    wild => "Dowolne symbole", "Wild symbols";
    wild_hint => "Gildia Naukowców, Babilon i inne efekty", "Scientists Guild, Babylon and other effects";
    use_result => "Wpisz {n} pkt", "Use {n} pts";
    finish_game => "Zakończ grę", "Finish game";
    missing_scores => "Puste pola: {n}. Policzymy je jako 0. Zakończyć grę?", "{n} empty fields will count as 0. Finish the game?";
    total => "Suma", "Total";
    next_cat => "Następna", "Next";

    results_title => "Wyniki", "Results";
    edit_scores => "Edytuj punkty", "Edit scores";
    share_csv => "Udostępnij CSV", "Share CSV";
    save_csv => "Zapisz CSV", "Save CSV";
    home => "Ekran główny", "Home";
    rematch => "Rewanż", "Rematch";
    breakdown => "Rozkład punktów", "Score breakdown";
    tiebreak => "Remis rozstrzygają monety", "Ties are broken by coins";

    history_title => "Historia gier", "Game history";
    export_all => "Eksportuj wszystko (CSV)", "Export all (CSV)";
    games_count => "Rozegranych gier: {n}", "Games played: {n}";

    stats_title => "Statystyki", "Statistics";
    players_stats => "Gracze", "Players";
    wonders_stats => "Cuda", "Wonders";
    games_col => "Gry", "Games";
    wins_col => "Wygr.", "Wins";
    avg_col => "Śr.", "Avg";
    best_col => "Rekord", "Best";
    no_stats => "Statystyki pojawią się po pierwszej zakończonej grze.", "Statistics appear after your first finished game.";

    settings_title => "Ustawienia", "Settings";
    language => "Język", "Language";
    csv_sep => "Separator w plikach CSV", "CSV separator";
    csv_sep_hint => "Średnik dla polskiego Excela, przecinek dla Google Sheets i Numbers.", "Semicolon for Excel with European settings, comma for Google Sheets and Numbers.";
    semicolon => "Średnik ;", "Semicolon ;";
    comma => "Przecinek ,", "Comma ,";
    data => "Dane", "Data";
    games_stored => "Zapisane gry: {n}", "Saved games: {n}";
    known_players => "Zapamiętani gracze", "Remembered players";
    delete_all => "Usuń wszystkie gry", "Delete all games";
    delete_all_q => "Usunąć całą historię gier? Tego nie da się cofnąć. Najpierw możesz wyeksportować CSV.", "Delete the whole game history? This cannot be undone. You can export a CSV first.";
    about => "O aplikacji", "About";
    about_text => "Nieoficjalny pomocnik do gry planszowej 7 Wonders. Dane zapisywane są tylko w pamięci telefonu.", "Unofficial helper for the 7 Wonders board game. Data stays on your phone.";
    saved_to => "Zapisano: {path}", "Saved: {path}";
    export_failed => "Eksport nie powiódł się: {e}", "Export failed: {e}";
}

pub fn t(lang: Lang) -> &'static T {
    match lang {
        Lang::Pl => &PL,
        Lang::En => &EN,
    }
}

/// Replace `{key}` placeholders.
pub fn fill(template: &str, args: &[(&str, &str)]) -> String {
    let mut s = template.to_string();
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}
