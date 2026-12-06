use leptos::prelude::*;
use wonders_core::Category;

use crate::components::{export_games, icon, wonder_label, TopBar};
use crate::platform;
use crate::screens::setup::avatar;
use crate::state::{Screen, Store};

#[component]
pub fn Results(id: String) -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let lang = store.lang_now();
    let Some(game) = store.data.with_untracked(|d| d.game(&id).cloned()) else {
        return view! { <div class="screen"><TopBar title=t.results_title/></div> }.into_any();
    };
    let cats = game.categories();
    let standings = game.standings();
    let expanded = RwSignal::new(None::<usize>);

    // Bars share one scale so players can be compared at a glance.
    let positive = |seat: usize| -> i32 { cats.iter().map(|c| game.score(seat).points(*c).max(0)).sum() };
    let scale = standings.iter().map(|s| positive(s.seat)).max().unwrap_or(1).max(1) as f32;

    let podium_slot = |rank: usize| {
        standings.get(rank).map(|s| {
            let seat = &game.seats[s.seat];
            let (wname, color) = wonder_label(&seat.wonder, lang);
            let cls = match rank {
                0 => "podium-step first",
                1 => "podium-step second",
                _ => "podium-step third",
            };
            view! {
                <div class=cls style=format!("--accent:{color}")>
                    {(rank == 0).then(|| view! { <span class="crown">{icon("trophy")}</span> })}
                    {avatar(&seat.name)}
                    <strong class="podium-name">{seat.name.clone()}</strong>
                    <small>{wname}</small>
                    <div class="podium-block">
                        <span class="podium-place">{s.place}</span>
                        <span class="podium-pts">{s.total}</span>
                    </div>
                </div>
            }
        })
    };
    let podium = view! { <div class="podium">{podium_slot(1)}{podium_slot(0)}{podium_slot(2)}</div> };

    let ranking = standings
        .iter()
        .map(|s| {
            let seat_i = s.seat;
            let seat = &game.seats[seat_i];
            let score = game.score(seat_i);
            let (wname, color) = wonder_label(&seat.wonder, lang);
            let segments = cats
                .iter()
                .filter(|c| score.points(**c) > 0)
                .map(|c| {
                    let w = score.points(*c) as f32 / scale * 100.0;
                    view! { <span class="seg" style=format!("width:{w:.2}%;background:{}", c.color())></span> }
                })
                .collect_view();
            let details = cats
                .iter()
                .map(|c| {
                    let extra = match *c {
                        Category::Treasury => format!(" ({}◉)", score.coins()),
                        _ => String::new(),
                    };
                    view! {
                        <div class="detail" style=format!("--cat:{}", c.color())>
                            <span class="cat-glyph">{c.icon()}</span>
                            <span class="detail-name">{c.name(lang)}{extra}</span>
                            <b>{score.points(*c)}</b>
                        </div>
                    }
                })
                .collect_view();
            view! {
                <button class="rank-row" class:winner=s.place == 1 on:click=move |_| expanded.update(|e| *e = if *e == Some(seat_i) { None } else { Some(seat_i) })>
                    <div class="rank-main">
                        <span class="rank-place">{s.place}</span>
                        {avatar(&seat.name)}
                        <div class="rank-who">
                            <span class="player-name">{seat.name.clone()}</span>
                            <small style:color=color>{wname}" "{seat.side.label()}</small>
                        </div>
                        <span class="rank-total">{s.total}<small>{t.pts}</small></span>
                    </div>
                    <div class="bar">{segments}</div>
                    <Show when=move || expanded.get() == Some(seat_i)>
                        <div class="details">{details.clone()}</div>
                    </Show>
                </button>
            }
        })
        .collect_view();

    let legend = cats
        .iter()
        .map(|c| view! { <span class="legend-item"><i class="dot" style:background=c.color()></i>{c.name(lang)}</span> })
        .collect_view();

    let share_game = {
        let g = game.clone();
        move |_| export_games(store, vec![g.clone()], true)
    };
    let save_game = {
        let g = game.clone();
        move |_| export_games(store, vec![g.clone()], false)
    };
    let edit = {
        let id = id.clone();
        move |_| store.go(Screen::Score(id.clone()))
    };
    let rematch = {
        let g = game.clone();
        move |_| {
            store.begin_setup(g.seats.iter().map(|s| s.name.clone()).collect());
            store.draft.update(|d| {
                d.set_edition(g.edition);
                d.packs = g.packs.clone();
                d.side_mode = g.side_mode;
            });
            store.reset(vec![Screen::Home, Screen::Players]);
        }
    };
    let delete = {
        let id = id.clone();
        move |_| {
            let id = id.clone();
            store.ask(t.abandon_q.to_string(), t.delete, true, move || {
                store.data.update(|d| d.delete_game(&id));
                store.reset(vec![Screen::Home]);
            });
        }
    };

    view! {
        <div class="screen results">
            <TopBar title=t.results_title subtitle=platform::local_datetime(game.created_at)>
                <button class="icon-btn subtle" aria-label=t.delete on:click=delete>{icon("trash")}</button>
            </TopBar>
            <main class="content">
                {podium}
                <section class="section">
                    <div class="section-head">
                        <h2 class="section-title">{t.breakdown}</h2>
                        <small class="muted">{t.tiebreak}</small>
                    </div>
                    <div class="legend">{legend}</div>
                    <div class="list">{ranking}</div>
                </section>
                <div class="action-grid">
                    <button class="btn primary" on:click=share_game>{icon("share")}{t.share_csv}</button>
                    <button class="btn ghost" on:click=save_game>{icon("download")}{t.save_csv}</button>
                    <button class="btn ghost" on:click=edit>{icon("edit")}{t.edit_scores}</button>
                    <button class="btn ghost" on:click=rematch>{icon("redo")}{t.rematch}</button>
                </div>
                <button class="btn ghost block" on:click=move |_| store.reset(vec![Screen::Home])>{t.home}</button>
            </main>
        </div>
    }
    .into_any()
}
