//! A game in progress: the table view and the score pad.

use leptos::prelude::*;
use wonders_core::scoring::science_best;
use wonders_core::{Category, GameStatus, Wonder};

use crate::components::{icon, wonder_label, Footer, NumberField, Sheet, TopBar};
use crate::i18n::fill;
use crate::platform;
use crate::screens::setup::avatar;
use crate::state::{Screen, Store};

#[component]
pub fn GameTable(id: String) -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let lang = store.lang_now();
    let Some(game) = store.data.with_untracked(|d| d.game(&id).cloned()) else {
        return view! { <div class="screen"><TopBar title=t.game_title/></div> }.into_any();
    };
    let n = game.seats.len().max(1);
    let id_score = id.clone();
    let id_del = id.clone();

    let seats = game
        .seats
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let angle = -90.0 + 360.0 * i as f64 / n as f64;
            let (x, y) = (50.0 + 38.0 * angle.to_radians().cos(), 50.0 + 38.0 * angle.to_radians().sin());
            let (wname, color) = wonder_label(&s.wonder, lang);
            view! {
                <div class="table-seat reveal" style=format!("left:{x:.2}%;top:{y:.2}%;--accent:{color};--delay:{}ms", i * 70)>
                    {avatar(&s.name)}
                    <span class="ts-name">{s.name.clone()}</span>
                    <span class="ts-wonder">{wname}" "<b>{s.side.label()}</b></span>
                </div>
            }
        })
        .collect_view();

    let rows = game
        .seats
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let w = Wonder::by_id(&s.wonder);
            let color = w.map(|w| w.color).unwrap_or("#888");
            view! {
                <div class="seat-line" style=format!("--accent:{color}")>
                    <span class="seat-no">{i + 1}</span>
                    <span class="player-name">{s.name.clone()}</span>
                    <span class="seat-wonder">
                        {w.map(|w| w.name(lang)).unwrap_or("?")}
                        <span class="side-tag">{s.side.label()}</span>
                    </span>
                </div>
            }
        })
        .collect_view();

    let packs = if game.packs.is_empty() {
        game.edition.name(lang).to_string()
    } else {
        game.packs.iter().map(|p| p.name(lang)).collect::<Vec<_>>().join(" · ")
    };

    let delete = move |_| {
        let id = id_del.clone();
        store.ask(t.abandon_q.to_string(), t.delete, true, move || {
            store.data.update(|d| d.delete_game(&id));
            store.reset(vec![Screen::Home]);
        });
    };

    view! {
        <div class="screen">
            <TopBar title=t.game_title subtitle=fill(t.started_at, &[("t", &platform::local_datetime(game.created_at))])>
                <button class="icon-btn subtle" aria-label=t.abandon on:click=delete>{icon("trash")}</button>
            </TopBar>
            <main class="content">
                <div class="round-table">
                    <div class="table-center">
                        <div class="table-emblem">{icon("pillar")}</div>
                        <small>{packs}</small>
                    </div>
                    {seats}
                </div>
                <section class="section">
                    <h2 class="section-title">{t.table}</h2>
                    <div class="list">{rows}</div>
                </section>
            </main>
            <Footer>
                <button class="btn primary block" on:click=move |_| store.go(Screen::Score(id_score.clone()))>
                    {icon("calc")}{t.enter_scores}
                </button>
            </Footer>
        </div>
    }
    .into_any()
}

#[component]
pub fn ScoreSheet(id: String) -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let lang = store.lang_now();
    let Some(g0) = store.data.with_untracked(|d| d.game(&id).cloned()) else {
        return view! { <div class="screen"><TopBar title=t.score_title/></div> }.into_any();
    };
    let id = StoredValue::new(id);
    let cats = StoredValue::new(g0.categories());
    let seats = StoredValue::new(g0.seats.clone());
    let n_cats = g0.categories().len();
    let cat_idx = RwSignal::new(0usize);
    let sheet_mode = RwSignal::new(false);

    let value = move |seat: usize, cat: Category| -> Signal<Option<i32>> {
        Signal::derive(move || {
            id.with_value(|id| store.data.with(|d| d.game(id).and_then(|g| g.scores.get(seat)).and_then(|s| s.values.get(&cat).copied())))
        })
    };
    let set_value = move |seat: usize, cat: Category, v: Option<i32>| {
        id.with_value(|id| store.update_game(id, |g| g.score_mut(seat).set(cat, v)));
    };
    let points = move |seat: usize, cat: Category| -> i32 {
        id.with_value(|id| store.data.with(|d| d.game(id).map(|g| g.score(seat).points(cat)).unwrap_or(0)))
    };
    let total = move |seat: usize| -> i32 { id.with_value(|id| store.data.with(|d| d.game(id).map(|g| g.total(seat)).unwrap_or(0))) };
    let cat_done = move |cat: Category| -> bool {
        id.with_value(|id| store.data.with(|d| d.game(id).is_some_and(|g| (0..g.seats.len()).all(|i| g.score(i).has(cat)))))
    };
    let missing = move || -> usize {
        id.with_value(|id| {
            store.data.with_untracked(|d| {
                d.game(id).map_or(0, |g| {
                    let cats = g.categories();
                    (0..g.seats.len()).map(|i| cats.iter().filter(|c| !g.score(i).has(**c)).count()).sum()
                })
            })
        })
    };

    // Science calculator
    let calc_open = RwSignal::new(false);
    let calc_seat = RwSignal::new(0usize);
    let sym = [RwSignal::new(None::<i32>), RwSignal::new(None), RwSignal::new(None), RwSignal::new(None)];
    let best = Memo::new(move |_| {
        let v = |i: usize| sym[i].get().unwrap_or(0).max(0) as u32;
        science_best(v(0), v(1), v(2), v(3).min(6))
    });
    let open_calc = move |seat: usize| {
        for s in sym {
            s.set(None);
        }
        calc_seat.set(seat);
        calc_open.set(true);
    };
    let calc_title = Signal::derive(move || {
        let who = seats.with_value(|s| s.get(calc_seat.get()).map(|s| s.name.clone()).unwrap_or_default());
        format!("{} · {}", t.science_calc, who)
    });

    let finish = move |_| {
        let done = move || {
            let id = id.get_value();
            store.update_game(&id, |g| {
                g.status = GameStatus::Finished;
                g.finished_at.get_or_insert(platform::now_ms());
            });
            store.reset(vec![Screen::Home, Screen::Results(id)]);
        };
        let m = missing();
        if m > 0 {
            store.ask(fill(t.missing_scores, &[("n", &m.to_string())]), t.finish_game, false, done);
        } else {
            done();
        }
    };

    let tabs = move || {
        cats.get_value()
            .into_iter()
            .enumerate()
            .map(|(i, c)| {
                view! {
                    <button class="cat-tab" class:active=move || cat_idx.get() == i class:done=move || cat_done(c)
                        style=format!("--cat:{}", c.color())
                        on:click=move |_| { cat_idx.set(i); sheet_mode.set(false); }>
                        <span class="cat-glyph">{c.icon()}</span>
                        <span>{c.name(lang)}</span>
                        <span class="tick">{icon("check")}</span>
                    </button>
                }
            })
            .collect_view()
    };

    let panel = move || {
        let cat = cats.with_value(|c| c[cat_idx.get().min(c.len() - 1)]);
        untrack(move || {
            let rows = seats
                .get_value()
                .into_iter()
                .enumerate()
                .map(|(i, s)| {
                    let (wname, color) = wonder_label(&s.wonder, lang);
                    view! {
                        <div class="score-row">
                            {avatar(&s.name)}
                            <div class="score-who">
                                <span class="player-name">{s.name.clone()}</span>
                                <small style:color=color>{wname}" "{s.side.label()}</small>
                            </div>
                            {(cat == Category::Science).then(|| view! {
                                <button class="icon-btn calc-btn" aria-label=t.science_calc on:click=move |_| open_calc(i)>{icon("calc")}</button>
                            })}
                            <div class="score-input">
                                <NumberField
                                    value=value(i, cat)
                                    on_change=Callback::new(move |v| set_value(i, cat, v))
                                    negative=cat.allows_negative()
                                    label=s.name.clone()
                                />
                                {(cat == Category::Treasury).then(|| view! {
                                    <small class="derived">{move || fill(t.coins_pts, &[("n", &points(i, cat).to_string())])}</small>
                                })}
                                {(cat == Category::Debt).then(|| view! {
                                    <small class="derived">{move || format!("{} {}", points(i, cat), t.pts)}</small>
                                })}
                            </div>
                        </div>
                    }
                })
                .collect_view();
            view! {
                <div class="cat-panel slide-in" style=format!("--cat:{}", cat.color())>
                    <div class="cat-title">
                        <span class="cat-badge">{cat.icon()}</span>
                        <div>
                            <h2>{cat.name(lang)}</h2>
                            <p class="hint">{cat.hint(lang)}</p>
                        </div>
                    </div>
                    <div class="list">{rows}</div>
                </div>
            }
        })
    };

    let table = move || {
        let seats_v = seats.get_value();
        let head = seats_v.iter().map(|s| view! { <th>{avatar(&s.name)}<small>{s.name.clone()}</small></th> }).collect_view();
        let body = cats
            .get_value()
            .into_iter()
            .enumerate()
            .map(|(ci, c)| {
                let cells = (0..seats_v.len())
                    .map(|i| {
                        view! {
                            <td on:click=move |_| { cat_idx.set(ci); sheet_mode.set(false); }>
                                {move || if value(i, c).get().is_some() { points(i, c).to_string() } else { "·".into() }}
                            </td>
                        }
                    })
                    .collect_view();
                view! {
                    <tr style=format!("--cat:{}", c.color())>
                        <th class="row-head"><span class="cat-glyph">{c.icon()}</span>{c.name(lang)}</th>
                        {cells}
                    </tr>
                }
            })
            .collect_view();
        let totals = (0..seats_v.len()).map(|i| view! { <td>{move || total(i)}</td> }).collect_view();
        view! {
            <div class="table-wrap slide-in">
                <table class="score-table">
                    <thead><tr><th></th>{head}</tr></thead>
                    <tbody>{body}</tbody>
                    <tfoot><tr><th class="row-head">{t.total}</th>{totals}</tr></tfoot>
                </table>
            </div>
        }
    };

    let totals_strip = move || {
        seats
            .get_value()
            .into_iter()
            .enumerate()
            .map(|(i, s)| view! { <span class="total-chip">{s.name.clone()}<b>{move || total(i)}</b></span> })
            .collect_view()
    };

    let is_last = move || cat_idx.get() + 1 >= n_cats;

    view! {
        <div class="screen score-screen">
            <TopBar title=t.score_title>
                <button class="icon-btn" aria-label=t.sheet on:click=move |_| sheet_mode.update(|m| *m = !*m)>
                    {move || if sheet_mode.get() { icon("list") } else { icon("table") }}
                </button>
            </TopBar>
            <nav class="cat-tabs">{tabs}</nav>
            <main class="content">
                {move || if sheet_mode.get() { table().into_any() } else { panel().into_any() }}
            </main>
            <div class="totals-strip">{totals_strip}</div>
            <Footer>
                <Show when=move || { !sheet_mode.get() && cat_idx.get() > 0 }>
                    <button class="btn ghost" on:click=move |_| cat_idx.update(|i| *i = i.saturating_sub(1))>{icon("back")}</button>
                </Show>
                {move || if !sheet_mode.get() && !is_last() {
                    view! {
                        <button class="btn primary grow" on:click=move |_| cat_idx.update(|i| *i += 1)>
                            {t.next_cat}{icon("chevron")}
                        </button>
                    }.into_any()
                } else {
                    view! { <button class="btn primary grow" on:click=finish>{icon("trophy")}{t.finish_game}</button> }.into_any()
                }}
            </Footer>

            <Sheet open=calc_open title=calc_title>
                <div class="calc">
                    {[(0usize, t.tablets, "▭"), (1, t.compasses, "△"), (2, t.gears, "⚙"), (3, t.wild, "✱")].into_iter().map(|(i, label, glyph)| view! {
                        <div class="calc-row">
                            <span class="calc-glyph">{glyph}</span>
                            <span class="calc-label">{label}{(i == 3).then(|| view! { <small>{t.wild_hint}</small> })}</span>
                            <NumberField value=sym[i] on_change=Callback::new(move |v| sym[i].set(v)) label=label/>
                        </div>
                    }).collect_view()}
                    <div class="calc-result">
                        <span class="calc-points">{move || best.get().0}</span>
                        <small>{move || { let (_, (a, b, c)) = best.get(); format!("▭ {a} · △ {b} · ⚙ {c}") }}</small>
                    </div>
                    <button class="btn primary block" on:click=move |_| {
                        set_value(calc_seat.get_untracked(), Category::Science, Some(best.get_untracked().0 as i32));
                        calc_open.set(false);
                    }>
                        {move || fill(t.use_result, &[("n", &best.get().0.to_string())])}
                    </button>
                </div>
            </Sheet>
        </div>
    }
    .into_any()
}
