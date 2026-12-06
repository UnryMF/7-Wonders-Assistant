//! Reusable UI pieces.

use leptos::prelude::*;
use wonders_core::{Game, GameStatus, Lang, Wonder};

use crate::i18n::fill;
use crate::platform;
use crate::state::{Screen, Store};

/// Simple stroke icons drawn for this app (24×24 grid).
pub fn icon(name: &'static str) -> impl IntoView {
    let body = match name {
        "back" => r#"<path d="M15 18l-6-6 6-6"/>"#,
        "close" => r#"<path d="M18 6L6 18M6 6l12 12"/>"#,
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "check" => r#"<path d="M20 6L9 17l-5-5"/>"#,
        "settings" => r#"<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>"#,
        "history" => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>"#,
        "stats" => r#"<path d="M5 20V11M12 20V5M19 20v-6M3 20h18"/>"#,
        "shuffle" => r#"<path d="M16 4h4v4M4 20L20 4M20 16v4h-4M14 14l6 6M4 4l5 5"/>"#,
        "grip" => r#"<circle cx="9" cy="6" r="1.2"/><circle cx="15" cy="6" r="1.2"/><circle cx="9" cy="12" r="1.2"/><circle cx="15" cy="12" r="1.2"/><circle cx="9" cy="18" r="1.2"/><circle cx="15" cy="18" r="1.2"/>"#,
        "share" => r#"<circle cx="18" cy="5" r="2.5"/><circle cx="6" cy="12" r="2.5"/><circle cx="18" cy="19" r="2.5"/><path d="M8.2 10.8l7.6-4.6M8.2 13.2l7.6 4.6"/>"#,
        "download" => r#"<path d="M12 3v12M7 10l5 5 5-5M5 21h14"/>"#,
        "trash" => r#"<path d="M3 6h18M9 6V4h6v2M6 6l1 14h10l1-14"/>"#,
        "edit" => r#"<path d="M4 20h4L19 9l-4-4L4 16v4zM13 7l4 4"/>"#,
        "trophy" => r#"<path d="M8 4h8v5a4 4 0 01-8 0V4zM8 6H5a3 3 0 003 4M16 6h3a3 3 0 01-3 4M12 13v4M8 21h8M10 17h4v4h-4z"/>"#,
        "calc" => r#"<rect x="5" y="3" width="14" height="18" rx="2"/><path d="M8 7h8M8 12h1M12 12h1M16 12h0M8 16h1M12 16h1M16 12v4"/>"#,
        "dice" => r#"<rect x="4" y="4" width="16" height="16" rx="3"/><circle cx="9" cy="9" r="1.2"/><circle cx="15" cy="15" r="1.2"/><circle cx="15" cy="9" r="1.2"/><circle cx="9" cy="15" r="1.2"/>"#,
        "users" => r#"<circle cx="9" cy="8" r="3.5"/><path d="M3 20a6 6 0 0112 0M16 4.5a3.5 3.5 0 010 7M18 14a6 6 0 013 6"/>"#,
        "play" => r#"<path d="M7 4l13 8-13 8z"/>"#,
        "table" => r#"<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 10h18M9 10v10M15 10v10"/>"#,
        "list" => r#"<path d="M8 6h13M8 12h13M8 18h13M3 6h1M3 12h1M3 18h1"/>"#,
        "redo" => r#"<path d="M20 12a8 8 0 11-2.3-5.6M20 4v5h-5"/>"#,
        "chevron" => r#"<path d="M9 6l6 6-6 6"/>"#,
        "pillar" => r#"<path d="M4 21h16M5 18h14M6 18V8M10 18V8M14 18V8M18 18V8M3 8h18L12 3z"/>"#,
        _ => "",
    };
    view! {
        <svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" inner_html=body></svg>
    }
}

#[component]
pub fn TopBar(
    #[prop(into)] title: String,
    #[prop(optional, into)] subtitle: Option<String>,
    #[prop(default = true)] back: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let store = expect_context::<Store>();
    view! {
        <header class="topbar">
            {back.then(|| view! {
                <button class="icon-btn" aria-label="back" on:click=move |_| store.back()>{icon("back")}</button>
            })}
            <div class="topbar-titles">
                <h1>{title}</h1>
                {subtitle.map(|s| view! { <p class="topbar-sub">{s}</p> })}
            </div>
            <div class="topbar-actions">{children.map(|c| c())}</div>
        </header>
    }
}

/// Progress indicator for the four setup steps.
#[component]
pub fn Steps(step: u8) -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let names = [t.players_title, t.packs_title, t.order_title, t.wonders_title];
    view! {
        <ol class="steps">
            {names.into_iter().enumerate().map(|(i, n)| {
                let i = i as u8 + 1;
                let cls = if i < step { "done" } else if i == step { "current" } else { "" };
                view! { <li class=cls><span class="step-dot">{i}</span><span class="step-name">{n}</span></li> }
            }).collect_view()}
        </ol>
    }
}

/// Sticky action area at the bottom of a screen.
#[component]
pub fn Footer(children: Children) -> impl IntoView {
    view! { <footer class="footer">{children()}</footer> }
}

/// Bottom sheet. Closes on backdrop tap and on the Android back button.
#[component]
pub fn Sheet(open: RwSignal<bool>, #[prop(into)] title: Signal<String>, children: ChildrenFn) -> impl IntoView {
    let store = expect_context::<Store>();
    Effect::new(move |prev: Option<bool>| {
        let is_open = open.get();
        if is_open {
            store.set_dismiss(Some(Callback::new(move |_| open.set(false))));
        } else if prev == Some(true) {
            store.set_dismiss(None);
        }
        is_open
    });
    view! {
        <Show when=move || open.get()>
            <div class="overlay" on:click=move |_| open.set(false)>
                <div class="sheet" on:click=|ev| ev.stop_propagation()>
                    <div class="sheet-grip"></div>
                    <div class="sheet-head">
                        <h2>{move || title.get()}</h2>
                        <button class="icon-btn" on:click=move |_| open.set(false)>{icon("close")}</button>
                    </div>
                    <div class="sheet-body">{children()}</div>
                </div>
            </div>
        </Show>
    }
}

/// Integer input with − / + buttons (and ± when negatives are allowed,
/// because Android's numeric keyboard has no minus key).
#[component]
pub fn NumberField(
    #[prop(into)] value: Signal<Option<i32>>,
    on_change: Callback<Option<i32>>,
    #[prop(default = false)] negative: bool,
    #[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
    let clamp = move |v: i32| if negative { v.clamp(-999, 999) } else { v.clamp(0, 999) };
    let set = move |v: Option<i32>| on_change.run(v.map(clamp));
    let step = move |d: i32| set(Some(value.get_untracked().unwrap_or(0) + d));
    view! {
        <div class="numfield">
            <button class="step" tabindex="-1" aria-label="minus" on:click=move |_| step(-1)>"−"</button>
            <input
                class="numinput"
                type="text"
                inputmode="numeric"
                autocomplete="off"
                placeholder="–"
                aria-label=label
                prop:value=move || value.get().map(|v| v.to_string()).unwrap_or_default()
                on:focus=move |ev| {
                    let el: web_sys::HtmlInputElement = event_target(&ev);
                    el.select();
                }
                on:input=move |ev| {
                    let s = event_target_value(&ev);
                    let s = s.trim().replace('−', "-");
                    if s.is_empty() {
                        set(None);
                    } else if let Ok(v) = s.parse::<i32>() {
                        set(Some(v));
                    }
                }
            />
            <button class="step" tabindex="-1" aria-label="plus" on:click=move |_| step(1)>"+"</button>
            {negative.then(|| view! {
                <button class="step sign" tabindex="-1" aria-label="negate"
                    on:click=move |_| set(Some(-value.get_untracked().unwrap_or(0))) >"±"</button>
            })}
        </div>
    }
}

#[component]
pub fn ToastHost() -> impl IntoView {
    let store = expect_context::<Store>();
    view! {
        {move || store.toast.get().map(|(id, msg)| view! {
            <div class="toast" data-id=id on:click=move |_| store.toast.set(None)>{msg}</div>
        })}
    }
}

#[component]
pub fn ConfirmHost() -> impl IntoView {
    let store = expect_context::<Store>();
    view! {
        {move || store.confirm.get().map(|req| {
            let t = store.t();
            let on_ok = req.on_ok;
            view! {
                <div class="overlay center" on:click=move |_| store.confirm.set(None)>
                    <div class="dialog" on:click=|ev| ev.stop_propagation()>
                        <p>{req.message.clone()}</p>
                        <div class="dialog-actions">
                            <button class="btn ghost" on:click=move |_| store.confirm.set(None)>{t.cancel}</button>
                            <button class=if req.danger { "btn danger" } else { "btn primary" }
                                on:click=move |_| { store.confirm.set(None); on_ok.run(()); }>
                                {req.ok_label.clone()}
                            </button>
                        </div>
                    </div>
                </div>
            }
        })}
    }
}

/// Wonder name with its accent colour.
pub fn wonder_label(id: &str, lang: Lang) -> (String, &'static str) {
    match Wonder::by_id(id) {
        Some(w) => (w.name(lang).to_string(), w.color),
        None => (id.to_string(), "#888"),
    }
}

/// One game in a list (home screen, history).
#[component]
pub fn GameRow(game: Game) -> impl IntoView {
    let store = expect_context::<Store>();
    let t = store.t();
    let lang = store.lang_now();
    let finished = game.status == GameStatus::Finished;
    let id = game.id.clone();
    let standings = game.standings();
    let winners = game.winners();
    let top = standings.first().map(|s| s.total).unwrap_or(0);
    let open = move |_| {
        let target = if finished { Screen::Results(id.clone()) } else { Screen::Game(id.clone()) };
        store.go(target);
    };
    let headline = if !finished {
        t.in_progress.to_string()
    } else if winners.len() > 1 {
        format!("{} · {}", t.winners, winners.join(", "))
    } else {
        winners.join(", ")
    };
    let chips = game
        .seats
        .iter()
        .map(|s| {
            let (_, color) = wonder_label(&s.wonder, lang);
            view! { <span class="chip mini"><i class="dot" style:background=color></i>{s.name.clone()}</span> }
        })
        .collect_view();
    view! {
        <button class="game-row" class:live=!finished on:click=open>
            <div class="game-row-main">
                <div class="game-row-top">
                    <span class="game-date">{platform::local_datetime(game.created_at)}</span>
                    {(!game.packs.is_empty()).then(|| view! {
                        <span class="game-packs">{game.packs.iter().map(|p| p.name(lang)).collect::<Vec<_>>().join(" · ")}</span>
                    })}
                </div>
                <div class="game-headline">
                    {if finished { Some(icon("trophy")) } else { None }}
                    <span>{headline}</span>
                    {finished.then(|| view! { <span class="game-score">{top}" "{t.pts}</span> })}
                </div>
                <div class="chips">{chips}</div>
            </div>
            <span class="row-chevron">{icon("chevron")}</span>
        </button>
    }
}

/// Export games as CSV through the platform (share sheet or Downloads).
pub fn export_games(store: Store, games: Vec<Game>, share: bool) {
    let (lang, sep) = store.data.with_untracked(|d| (d.settings.lang, d.settings.csv_separator));
    let tz = platform::tz_offset();
    let refs: Vec<&Game> = games.iter().collect();
    let csv = wonders_core::csv::export(&refs, lang, sep, tz);
    let name = wonders_core::csv::file_name(platform::now_ms(), tz);
    let t = store.t();
    leptos::task::spawn_local(async move {
        match platform::export_csv(&name, &csv, share).await {
            Ok(path) => {
                if !share {
                    store.show_toast(fill(t.saved_to, &[("path", &path)]));
                }
            }
            Err(e) => store.show_toast(fill(t.export_failed, &[("e", &e)])),
        }
    });
}
