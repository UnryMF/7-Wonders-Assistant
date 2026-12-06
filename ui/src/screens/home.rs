use leptos::prelude::*;
use wonders_core::GameStatus;

use crate::components::{icon, GameRow};
use crate::platform;
use crate::state::{Screen, Store};

#[component]
pub fn Home() -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();

    let live = Memo::new(move |_| {
        store.data.with(|d| {
            d.games.iter().find(|g| g.status == GameStatus::InProgress).map(|g| {
                (g.id.clone(), g.seats.iter().map(|s| s.name.clone()).collect::<Vec<_>>().join(", "), g.created_at)
            })
        })
    });
    let recent = Memo::new(move |_| store.data.with(|d| d.finished_games().take(4).cloned().collect::<Vec<_>>()));
    let has_games = Memo::new(move |_| store.data.with(|d| !d.games.is_empty()));

    let new_game = move |_| {
        store.begin_setup(vec![]);
        store.go(Screen::Players);
    };

    view! {
        <div class="screen home">
            <header class="hero">
                <button class="icon-btn hero-settings" aria-label=t.settings on:click=move |_| store.go(Screen::Settings)>
                    {icon("settings")}
                </button>
                <div class="hero-emblem">{icon("pillar")}</div>
                <h1 class="hero-title">{t.app_title}</h1>
                <p class="hero-sub">{t.app_subtitle}</p>
            </header>

            <main class="content">
                {move || live.get().map(|(id, names, at)| view! {
                    <button class="card live-card" on:click=move |_| store.go(Screen::Game(id.clone()))>
                        <span class="pulse"></span>
                        <div class="live-text">
                            <strong>{t.continue_game}</strong>
                            <small>{names}</small>
                            <small class="muted">{platform::local_datetime(at)}</small>
                        </div>
                        <span class="row-chevron">{icon("chevron")}</span>
                    </button>
                })}

                <button class="cta" on:click=new_game>
                    <span class="cta-icon">{icon("plus")}</span>
                    <span class="cta-text">
                        <strong>{t.new_game}</strong>
                        <small>{t.new_game_sub}</small>
                    </span>
                </button>

                <div class="tiles">
                    <button class="tile" on:click=move |_| store.go(Screen::History)>
                        {icon("history")}<span>{t.history}</span>
                    </button>
                    <button class="tile" on:click=move |_| store.go(Screen::Stats)>
                        {icon("stats")}<span>{t.stats}</span>
                    </button>
                </div>

                <section class="section">
                    <div class="section-head">
                        <h2 class="section-title">{t.recent_games}</h2>
                        <Show when=move || has_games.get()>
                            <button class="link" on:click=move |_| store.go(Screen::History)>{t.see_all}</button>
                        </Show>
                    </div>
                    <Show when=move || !recent.get().is_empty() fallback=move || view! { <p class="empty">{t.no_games}</p> }>
                        <div class="list">
                            <For each=move || recent.get() key=|g| format!("{}:{:?}", g.id, g.standings().iter().map(|s| s.total).collect::<Vec<_>>()) children=|g| view! { <GameRow game=g/> }/>
                        </div>
                    </Show>
                </section>
            </main>
        </div>
    }
}
