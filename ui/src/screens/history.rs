use leptos::prelude::*;
use wonders_core::{stats, Wonder};

use crate::components::{export_games, icon, GameRow, TopBar};
use crate::i18n::fill;
use crate::screens::setup::avatar;
use crate::state::Store;

#[component]
pub fn History() -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let games = Memo::new(move |_| store.data.with(|d| d.games.clone()));
    let finished = move || store.data.with(|d| d.finished_games().count());
    let export_all = move |_| export_games(store, store.data.with_untracked(|d| d.games.clone()), true);

    view! {
        <div class="screen">
            <TopBar title=t.history_title subtitle=fill(t.games_count, &[("n", &finished().to_string())])>
                <button class="icon-btn" aria-label=t.export_all on:click=export_all>{icon("share")}</button>
            </TopBar>
            <main class="content">
                <Show when=move || !games.get().is_empty() fallback=move || view! { <p class="empty">{t.no_games}</p> }>
                    <div class="list">
                        <For
                            each=move || games.get()
                            key=|g| format!("{}:{:?}:{}", g.id, g.status, g.standings().iter().map(|s| s.total.to_string()).collect::<Vec<_>>().join(","))
                            children=|g| view! { <GameRow game=g/> }
                        />
                    </div>
                    <button class="btn ghost block" on:click=export_all>{icon("share")}{t.export_all}</button>
                </Show>
            </main>
        </div>
    }
}

#[component]
pub fn Stats() -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let lang = store.lang_now();
    let (players, wonders) = store.data.with_untracked(|d| (stats::players(d.finished_games()), stats::wonders(d.finished_games())));
    let empty = players.is_empty();
    let max_wins = players.iter().map(|p| p.wins).max().unwrap_or(1).max(1);

    let player_rows = players
        .into_iter()
        .map(|p| {
            let w = p.wins as f32 / max_wins as f32 * 100.0;
            view! {
                <div class="stat-row">
                    {avatar(&p.name)}
                    <div class="stat-main">
                        <div class="stat-line">
                            <span class="player-name">{p.name.clone()}</span>
                            <span class="stat-wins">{icon("trophy")}{p.wins}</span>
                        </div>
                        <div class="mini-bar"><span style=format!("width:{w:.1}%")></span></div>
                        <div class="stat-nums">
                            <span>{t.games_col}" "<b>{p.games}</b></span>
                            <span>{t.avg_col}" "<b>{format!("{:.1}", p.average())}</b></span>
                            <span>{t.best_col}" "<b>{p.best}</b></span>
                            <span><b>{format!("{:.0}%", p.win_rate() * 100.0)}</b></span>
                        </div>
                    </div>
                </div>
            }
        })
        .collect_view();

    let wonder_rows = wonders
        .into_iter()
        .map(|w| {
            let def = Wonder::by_id(&w.wonder);
            let color = def.map(|d| d.color).unwrap_or("#888");
            let name = def.map(|d| d.name(lang)).unwrap_or(&w.wonder).to_string();
            view! {
                <tr>
                    <td><i class="dot" style:background=color></i>{name}</td>
                    <td>{w.games}</td>
                    <td>{w.wins}</td>
                    <td>{format!("{:.1}", w.average())}</td>
                </tr>
            }
        })
        .collect_view();

    view! {
        <div class="screen">
            <TopBar title=t.stats_title/>
            <main class="content">
                {if empty {
                    view! { <p class="empty">{t.no_stats}</p> }.into_any()
                } else {
                    view! {
                        <section class="section">
                            <h2 class="section-title">{t.players_stats}</h2>
                            <div class="list">{player_rows}</div>
                        </section>
                        <section class="section">
                            <h2 class="section-title">{t.wonders_stats}</h2>
                            <div class="card">
                                <table class="stat-table">
                                    <thead><tr><th></th><th>{t.games_col}</th><th>{t.wins_col}</th><th>{t.avg_col}</th></tr></thead>
                                    <tbody>{wonder_rows}</tbody>
                                </table>
                            </div>
                        </section>
                    }.into_any()
                }}
            </main>
        </div>
    }
}
