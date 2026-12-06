//! The four setup steps: players, expansions, seating order, wonders.

use leptos::prelude::*;
use wonders_core::data::available_wonders;
use wonders_core::random::NotEnoughWonders;
use wonders_core::{Edition, Pack, SideMode, Side, Wonder, WONDERS};

use crate::components::{icon, Footer, Sheet, Steps, TopBar};
use crate::i18n::fill;
use crate::state::{Screen, Store};

/// Height of one row in the seating list, in px (row + gap; keep in sync with CSS).
const ROW: f64 = 68.0;

/// Stable hue for a player's avatar.
pub fn avatar_hue(name: &str) -> u32 {
    name.to_lowercase().bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 360
}

pub fn avatar(name: &str) -> impl IntoView {
    let initial = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    let hue = avatar_hue(name);
    view! { <span class="avatar" style=format!("--h:{hue}")>{initial}</span> }
}

fn not_enough_msg(store: &Store, e: NotEnoughWonders) -> String {
    fill(store.t().not_enough_wonders, &[("n", &e.needed.to_string()), ("m", &e.available.to_string())])
}

#[component]
pub fn PlayersStep() -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let draft = store.draft;
    let name = RwSignal::new(String::new());
    let error = RwSignal::new(None::<&'static str>);
    let input_ref = NodeRef::<leptos::html::Input>::new();

    let add = move |raw: &str| -> bool {
        let n: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        if n.is_empty() {
            return false;
        }
        let players = draft.with_untracked(|d| d.players.clone());
        if players.iter().any(|p| p.to_lowercase() == n.to_lowercase()) {
            error.set(Some(t.duplicate_name));
            return false;
        }
        if players.len() >= 8 {
            error.set(Some(t.too_many));
            return false;
        }
        draft.update(|d| d.players.push(n));
        error.set(None);
        true
    };
    let submit = move || {
        if add(&name.get_untracked()) {
            name.set(String::new());
        }
        if let Some(el) = input_ref.get_untracked() {
            let _ = el.focus();
        }
    };

    let suggestions = Memo::new(move |_| {
        let known = store.data.with(|d| d.known_players.clone());
        draft.with(|d| {
            known
                .into_iter()
                .filter(|k| !d.players.iter().any(|p| p.to_lowercase() == k.to_lowercase()))
                .take(16)
                .collect::<Vec<_>>()
        })
    });
    let last = store.data.with_untracked(|d| d.setup.last_players.clone());
    let can_reuse_last = {
        let last = last.clone();
        move || !last.is_empty() && draft.with(|d| d.players.is_empty())
    };
    let count = move || draft.with(|d| d.players.len());

    view! {
        <div class="screen">
            <TopBar title=t.new_game/>
            <Steps step=1/>
            <main class="content">
                <p class="hint">{t.players_hint}</p>
                <form class="add-row" on:submit=move |ev| { ev.prevent_default(); submit(); }>
                    <input
                        node_ref=input_ref
                        class="text-input"
                        type="text"
                        maxlength="20"
                        autocomplete="off"
                        autocapitalize="words"
                        enterkeyhint="done"
                        placeholder=t.player_name_ph
                        bind:value=name
                    />
                    <button class="btn primary square" type="submit" aria-label=t.add>{icon("plus")}</button>
                </form>
                {move || error.get().map(|e| view! { <p class="error">{e}</p> })}

                <Show when=can_reuse_last.clone()>
                    <button class="btn ghost block" on:click={
                        let last = last.clone();
                        move |_| draft.update(|d| d.players = last.clone())
                    }>
                        {icon("redo")}{t.same_as_last}
                    </button>
                </Show>

                <div class="list">
                    <For
                        each=move || draft.with(|d| d.players.clone())
                        key=|n| n.clone()
                        children=move |n| {
                            let remove = n.clone();
                            view! {
                                <div class="player-row pop-in">
                                    {avatar(&n)}
                                    <span class="player-name">{n.clone()}</span>
                                    <button class="icon-btn subtle" aria-label=t.delete
                                        on:click=move |_| draft.update(|d| d.players.retain(|p| *p != remove))>
                                        {icon("close")}
                                    </button>
                                </div>
                            }
                        }
                    />
                </div>
                <p class="counter">{move || format!("{} / 8", count())}</p>

                <Show when=move || !suggestions.get().is_empty()>
                    <section class="section">
                        <h2 class="section-title">{t.recent_players}</h2>
                        <div class="chips">
                            <For
                                each=move || suggestions.get()
                                key=|n| n.clone()
                                children=move |n| {
                                    let label = n.clone();
                                    view! {
                                        <button class="chip add" on:click=move |_| { add(&n); }>
                                            <span class="chip-plus">"+"</span>{label}
                                        </button>
                                    }
                                }
                            />
                        </div>
                    </section>
                </Show>
            </main>
            <Footer>
                <button class="btn primary block" disabled=move || count() < 2 on:click=move |_| store.go(Screen::Packs)>
                    {move || if count() < 2 { t.min_players.to_string() } else { t.next.to_string() }}
                </button>
            </Footer>
        </div>
    }
}

#[component]
pub fn PacksStep() -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let lang = store.lang_now();
    let draft = store.draft;

    let pack_card = move |p: Pack, ed: Edition| {
        let on = move || draft.with(|d| d.packs.contains(&p));
        let wonders: Vec<&'static Wonder> = WONDERS.iter().filter(|w| w.sources.contains(&(ed, p))).collect();
        let chips = if wonders.is_empty() {
            view! { <span class="chip mini ghost">{t.no_new_wonders}</span> }.into_any()
        } else {
            wonders
                .into_iter()
                .map(|w| {
                    let missing = move || {
                        draft.with(|d| w.requires.iter().filter(|r| !d.packs.contains(r)).map(|r| r.name(lang)).collect::<Vec<_>>())
                    };
                    view! {
                        <span class="chip mini" class:dim=move || !missing().is_empty()>
                            <i class="dot" style:background=w.color></i>{w.name(lang)}
                            {move || {
                                let m = missing();
                                (!m.is_empty()).then(|| view! { <em>{format!(" · {} {}", t.requires, m.join(", "))}</em> })
                            }}
                        </span>
                    }
                })
                .collect_view()
                .into_any()
        };
        view! {
            <button class="pack" class:on=on on:click=move |_| draft.update(|d| d.toggle_pack(p))>
                <div class="pack-text">
                    <div class="pack-title">
                        <strong>{p.name(lang)}</strong>
                        {p.year(ed).map(|y| view! { <span class="pack-year">{y}</span> })}
                    </div>
                    <p class="pack-desc">{p.description(lang)}</p>
                    <div class="chips">{chips}</div>
                </div>
                <span class="switch" aria-hidden="true"><span class="knob"></span></span>
            </button>
        }
    };

    let players = move || draft.with(|d| d.players.len());
    let pool_len = move || draft.with(|d| d.pool().len());
    let has_cities = move || draft.with(|d| d.packs.contains(&Pack::Cities));

    let next = move |_| {
        draft.update(|d| {
            if d.sync_order() {
                store.with_rng(|r| d.shuffle_order(r));
            }
        });
        store.go(Screen::Order);
    };

    view! {
        <div class="screen">
            <TopBar title=t.new_game/>
            <Steps step=2/>
            <main class="content">
                <section class="section">
                    <h2 class="section-title">{t.edition}</h2>
                    <div class="segmented">
                        {Edition::ALL.into_iter().map(|e| view! {
                            <button class:active=move || draft.with(|d| d.edition == e)
                                on:click=move |_| draft.update(|d| d.set_edition(e))>{e.name(lang)}</button>
                        }).collect_view()}
                    </div>
                </section>

                <section class="section">
                    <h2 class="section-title">{t.expansions}</h2>
                    {move || {
                        let ed = draft.with(|d| d.edition);
                        Pack::for_edition(ed).into_iter().filter(|p| !p.is_promo()).map(|p| pack_card(p, ed)).collect_view()
                    }}
                </section>

                {move || {
                    let ed = draft.with(|d| d.edition);
                    let promos: Vec<Pack> = Pack::for_edition(ed).into_iter().filter(|p| p.is_promo()).collect();
                    (!promos.is_empty()).then(|| view! {
                        <section class="section">
                            <h2 class="section-title">{t.promos}</h2>
                            {promos.into_iter().map(|p| pack_card(p, ed)).collect_view()}
                        </section>
                    })
                }}

                <section class="section">
                    <h2 class="section-title">{t.sides}</h2>
                    <div class="segmented grid2">
                        {SideMode::ALL.into_iter().map(|m| view! {
                            <button class:active=move || draft.with(|d| d.side_mode == m)
                                on:click=move |_| draft.update(|d| d.side_mode = m)>{m.name(lang)}</button>
                        }).collect_view()}
                    </div>
                </section>

                <section class="section">
                    <div class="section-head">
                        <h2 class="section-title">{t.wonder_pool}</h2>
                        <span class="badge" class:bad=move || pool_len() < players()>
                            {move || fill(t.pool_count, &[("n", &pool_len().to_string())])}
                        </span>
                    </div>
                    <p class="hint">{t.pool_hint}</p>
                    <div class="chips">
                        {move || {
                            let d = draft.get();
                            available_wonders(d.edition, &d.packs).into_iter().map(|w| {
                                let off = d.excluded.iter().any(|e| e == w.id);
                                view! {
                                    <button class="chip toggle" class:off=off on:click=move |_| draft.update(|d| d.toggle_excluded(w.id))>
                                        <i class="dot" style:background=w.color></i>{w.name(lang)}
                                    </button>
                                }
                            }).collect_view()
                        }}
                    </div>
                </section>

                <div class="warnings">
                    <Show when=move || { players() == 8 && !has_cities() }>
                        <p class="warn">{t.warn_8}</p>
                    </Show>
                    <Show when=move || players() == 2>
                        <p class="warn">{t.warn_2}</p>
                    </Show>
                    <Show when=move || pool_len() < players()>
                        <p class="error">{move || fill(t.not_enough_wonders, &[("n", &players().to_string()), ("m", &pool_len().to_string())])}</p>
                    </Show>
                </div>
            </main>
            <Footer>
                <button class="btn primary block" disabled=move || pool_len() < players() on:click=next>{t.next}</button>
            </Footer>
        </div>
    }
}

#[component]
pub fn OrderStep() -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let draft = store.draft;
    let list_ref = NodeRef::<leptos::html::Div>::new();
    let dragging = RwSignal::new(None::<String>);
    let drag_y = RwSignal::new(0.0f64);
    let grab = StoredValue::new(0.0f64);

    let list_top = move || list_ref.get_untracked().map(|el| el.get_bounding_client_rect().top()).unwrap_or(0.0);
    let count = move || draft.with(|d| d.order.len());

    let shuffle = move |_| draft.update(|d| store.with_rng(|r| d.shuffle_order(r)));
    let next = move |_| {
        let mut result = Ok(());
        draft.update(|d| {
            if !d.draws_valid() {
                result = store.with_rng(|r| d.draw_all(r));
            }
        });
        match result {
            Ok(()) => store.go(Screen::Wonders),
            Err(e) => store.show_toast(not_enough_msg(&store, e)),
        }
    };

    let row = move |name: String| {
        let pos = Memo::new({
            let name = name.clone();
            move |_| draft.with(|d| d.order.iter().position(|n| *n == name).unwrap_or(0))
        });
        let is_drag = {
            let name = name.clone();
            move || dragging.with(|d| d.as_deref() == Some(name.as_str()))
        };
        let neighbours = {
            let name = name.clone();
            move || {
                draft.with(|d| {
                    let n = d.order.len();
                    let i = d.order.iter().position(|x| *x == name)?;
                    if n < 3 {
                        return None;
                    }
                    Some((d.order[(i + n - 1) % n].clone(), d.order[(i + 1) % n].clone()))
                })
            }
        };
        let start = {
            let name = name.clone();
            move |ev: leptos::ev::PointerEvent| {
                ev.prevent_default();
                let el: web_sys::Element = event_target(&ev);
                let _ = el.set_pointer_capture(ev.pointer_id());
                let row_y = pos.get_untracked() as f64 * ROW;
                grab.set_value(ev.client_y() as f64 - list_top() - row_y);
                drag_y.set(row_y);
                dragging.set(Some(name.clone()));
            }
        };
        let is_drag_move = is_drag.clone();
        let moved = move |ev: leptos::ev::PointerEvent| {
            if !untrack(&is_drag_move) {
                return;
            }
            let n = draft.with_untracked(|d| d.order.len());
            let max = (n.saturating_sub(1)) as f64 * ROW;
            let y = (ev.client_y() as f64 - list_top() - grab.get_value()).clamp(0.0, max);
            drag_y.set(y);
            let target = (y / ROW).round() as usize;
            let cur = pos.get_untracked();
            if target != cur {
                draft.update(|d| d.move_player(cur, target));
            }
        };
        let end = move |_| dragging.set(None);
        let is_drag_style = is_drag.clone();
        view! {
            <div class="seat-row" class:dragging=is_drag
                style:transform=move || {
                    let y = if is_drag_style() { drag_y.get() } else { pos.get() as f64 * ROW };
                    format!("translateY({y}px)")
                }>
                <span class="seat-no">{move || pos.get() + 1}</span>
                {avatar(&name)}
                <div class="seat-text">
                    <span class="player-name">{name.clone()}</span>
                    {move || neighbours().map(|(l, r)| view! {
                        <small class="muted">{format!("← {l} · {r} →")}</small>
                    })}
                </div>
                <span class="drag-handle" aria-label="drag"
                    on:pointerdown=start
                    on:pointermove=moved
                    on:pointerup=end
                    on:pointercancel=end
                    on:lostpointercapture=end>
                    {icon("grip")}
                </span>
            </div>
        }
    };

    view! {
        <div class="screen">
            <TopBar title=t.new_game/>
            <Steps step=3/>
            <main class="content">
                <p class="hint">{t.order_hint}</p>
                <div class="seat-list" node_ref=list_ref style:height=move || format!("{}px", count() as f64 * ROW)>
                    <For each=move || draft.with(|d| d.players.clone()) key=|n| n.clone() children=row/>
                </div>
                <button class="btn ghost block" on:click=shuffle>{icon("shuffle")}{t.shuffle}</button>
            </main>
            <Footer>
                <button class="btn primary block" on:click=next>{t.next}</button>
            </Footer>
        </div>
    }
}

#[component]
pub fn WondersStep() -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let lang = store.lang_now();
    let draft = store.draft;
    let picker_open = RwSignal::new(false);
    let picker_for = RwSignal::new(String::new());

    let selected_n = move || draft.with(|d| d.selected.iter().filter(|s| d.order.contains(s)).count());
    let redraw = move |_| {
        let mut result = Ok(());
        draft.update(|d| {
            result = store.with_rng(|r| if d.selected.is_empty() { d.draw_all(r) } else { d.redraw_selected(r) });
        });
        if let Err(e) = result {
            store.show_toast(not_enough_msg(&store, e));
        }
    };
    let toggle_all = move |_| {
        draft.update(|d| {
            if d.selected.len() == d.order.len() {
                d.selected.clear();
            } else {
                d.selected = d.order.clone();
            }
        })
    };

    let card = move |(i, name, (wid, side)): (usize, String, (String, Side))| {
        let w = Wonder::by_id(&wid);
        let color = w.map(|w| w.color).unwrap_or("#888");
        let edition = draft.with_untracked(|d| d.edition);
        let source = w.and_then(|w| w.source_in(edition)).map(|p| p.name(lang)).unwrap_or("7 Wonders");
        let sel_name = name.clone();
        let selected = move || draft.with(|d| d.selected.contains(&sel_name));
        let toggle = {
            let n = name.clone();
            move |_| draft.update(|d| d.toggle_selected(&n))
        };
        let flip = {
            let n = name.clone();
            move |ev: leptos::ev::MouseEvent| {
                ev.stop_propagation();
                draft.update(|d| d.flip_side(&n));
            }
        };
        let pick = {
            let n = name.clone();
            move |ev: leptos::ev::MouseEvent| {
                ev.stop_propagation();
                picker_for.set(n.clone());
                picker_open.set(true);
            }
        };
        view! {
            <div class="wonder-card reveal" class:selected=selected style=format!("--accent:{color};--delay:{}ms", i * 60) on:click=toggle>
                <div class="wc-head">
                    <span class="seat-no">{i + 1}</span>
                    {avatar(&name)}
                    <span class="wc-player">{name.clone()}</span>
                    <span class="wc-check">{icon("check")}</span>
                </div>
                <div class="wc-body">
                    <div>
                        <div class="wc-name">{w.map(|w| w.name(lang)).unwrap_or("?")}</div>
                        <div class="wc-sub">{w.map(|w| w.monument(lang)).unwrap_or("")}" · "{source}</div>
                    </div>
                    <button class="side-pill" on:click=flip aria-label=t.sides>
                        <span class:on=side == Side::A>"A"</span>
                        <span class:on=side == Side::B>"B"</span>
                    </button>
                </div>
                <button class="link small wc-change" on:click=pick>{icon("edit")}{t.change}</button>
            </div>
        }
    };

    let picker_title = Signal::derive(move || format!("{} · {}", t.pick_wonder, picker_for.get()));

    view! {
        <div class="screen">
            <TopBar title=t.new_game/>
            <Steps step=4/>
            <main class="content">
                <div class="section-head">
                    <p class="hint">{t.wonders_hint}</p>
                </div>
                <div class="row-end">
                    <button class="link" on:click=toggle_all>
                        {move || if selected_n() == draft.with(|d| d.order.len()) { t.select_none } else { t.select_all }}
                    </button>
                </div>
                <div class="wonder-grid">
                    <For
                        each=move || draft.with(|d| d.order.iter().enumerate().map(|(i, n)| (i, n.clone(), d.draw_for(n).cloned().unwrap_or_default())).collect::<Vec<_>>())
                        key=|(i, n, d)| (*i, n.clone(), d.0.clone(), d.1)
                        children=card
                    />
                </div>
            </main>
            <Footer>
                <button class="btn ghost" on:click=redraw>
                    {icon("dice")}
                    {move || if selected_n() > 0 { fill(t.reroll_selected, &[("n", &selected_n().to_string())]) } else { t.reroll_all.to_string() }}
                </button>
                <button class="btn primary grow" on:click=move |_| store.start_game()>{icon("play")}{t.start_game}</button>
            </Footer>

            <Sheet open=picker_open title=picker_title>
                {move || {
                    let d = draft.get();
                    let who = picker_for.get();
                    let mine = d.draw_for(&who).map(|x| x.0.clone()).unwrap_or_default();
                    d.pool().into_iter().filter_map(Wonder::by_id).map(|w| {
                        let owner = d.draws.iter().find(|(n, x)| x.0 == w.id && *n != who && d.order.contains(n)).map(|(n, _)| n.clone());
                        let current = w.id == mine;
                        let who = who.clone();
                        view! {
                            <button class="pick-row" class:current=current
                                on:click=move |_| { draft.update(|d| d.set_wonder(&who, w.id)); picker_open.set(false); }>
                                <i class="dot big" style:background=w.color></i>
                                <span class="pick-name">{w.name(lang)}<small>{w.monument(lang)}</small></span>
                                {owner.map(|o| view! { <span class="chip mini ghost">{fill(t.taken_by, &[("name", &o)])}</span> })}
                                {current.then(|| icon("check"))}
                            </button>
                        }
                    }).collect_view()
                }}
            </Sheet>
        </div>
    }
}
