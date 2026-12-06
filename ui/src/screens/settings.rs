use leptos::prelude::*;
use wonders_core::Lang;

use crate::components::{icon, TopBar};
use crate::i18n::fill;
use crate::state::Store;

#[component]
pub fn SettingsScreen() -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let data = store.data;

    let lang_btn = move |l: Lang, label: &'static str| {
        view! {
            <button class:active=move || data.with(|d| d.settings.lang == l)
                on:click=move |_| data.update(|d| d.settings.lang = l)>{label}</button>
        }
    };
    let sep_btn = move |c: char, label: &'static str| {
        view! {
            <button class:active=move || data.with(|d| d.settings.csv_separator == c)
                on:click=move |_| data.update(|d| d.settings.csv_separator = c)>{label}</button>
        }
    };
    let delete_all = move |_| {
        store.ask(t.delete_all_q.to_string(), t.delete, true, move || data.update(|d| d.games.clear()));
    };

    view! {
        <div class="screen">
            <TopBar title=t.settings_title/>
            <main class="content">
                <section class="section">
                    <h2 class="section-title">{t.language}</h2>
                    <div class="segmented">
                        {lang_btn(Lang::Pl, "Polski")}
                        {lang_btn(Lang::En, "English")}
                    </div>
                </section>

                <section class="section">
                    <h2 class="section-title">{t.csv_sep}</h2>
                    <div class="segmented">
                        {sep_btn(';', t.semicolon)}
                        {sep_btn(',', t.comma)}
                    </div>
                    <p class="hint">{t.csv_sep_hint}</p>
                </section>

                <section class="section">
                    <h2 class="section-title">{t.known_players}</h2>
                    <div class="chips">
                        <For
                            each=move || data.with(|d| d.known_players.clone())
                            key=|n| n.clone()
                            children=move |n| {
                                let name = n.clone();
                                view! {
                                    <span class="chip">
                                        {n}
                                        <button class="chip-x" aria-label=t.delete on:click=move |_| data.update(|d| d.forget_player(&name))>
                                            {icon("close")}
                                        </button>
                                    </span>
                                }
                            }
                        />
                    </div>
                </section>

                <section class="section">
                    <h2 class="section-title">{t.data}</h2>
                    <p class="muted">{move || fill(t.games_stored, &[("n", &data.with(|d| d.games.len()).to_string())])}</p>
                    <button class="btn danger-ghost block" on:click=delete_all>{icon("trash")}{t.delete_all}</button>
                </section>

                <section class="section">
                    <h2 class="section-title">{t.about}</h2>
                    <div class="card about">
                        <div class="about-emblem">{icon("pillar")}</div>
                        <p>{t.about_text}</p>
                        <small class="muted">{format!("v{}", env!("CARGO_PKG_VERSION"))}" · github.com/UnryMF/7-Wonders-Assistant"</small>
                    </div>
                </section>
            </main>
        </div>
    }
}
