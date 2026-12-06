//! Global app state: persisted data, the game being set up, navigation,
//! toasts and confirmation dialogs.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wonders_core::data::available_wonders;
use wonders_core::random::{self, Draw, NotEnoughWonders};
use wonders_core::{AppData, Edition, Game, Lang, Pack, Rng, Seat, SideMode};

use crate::i18n::{self, T};
use crate::platform;

#[derive(Clone, Debug, PartialEq)]
pub enum Screen {
    Home,
    Players,
    Packs,
    Order,
    Wonders,
    Game(String),
    Score(String),
    Results(String),
    History,
    Stats,
    Settings,
}

/// A new game being set up (not persisted until it starts).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    /// Players in the order they were added.
    pub players: Vec<String>,
    pub edition: Edition,
    pub packs: Vec<Pack>,
    pub side_mode: SideMode,
    pub excluded: Vec<String>,
    /// Seating order (clockwise).
    pub order: Vec<String>,
    /// Wonder drawn for each player, by name.
    pub draws: Vec<(String, Draw)>,
    /// Players marked for a re-draw.
    pub selected: Vec<String>,
}

impl Draft {
    pub fn from_data(d: &AppData) -> Draft {
        Draft {
            edition: d.setup.edition,
            packs: d.setup.packs.clone(),
            side_mode: d.setup.side_mode,
            excluded: d.setup.excluded_wonders.clone(),
            ..Draft::default()
        }
    }

    /// Wonder ids that can be drawn.
    pub fn pool(&self) -> Vec<&'static str> {
        available_wonders(self.edition, &self.packs)
            .into_iter()
            .filter(|w| !self.excluded.iter().any(|e| e == w.id))
            .map(|w| w.id)
            .collect()
    }

    pub fn set_edition(&mut self, e: Edition) {
        self.edition = e;
        let valid = Pack::for_edition(e);
        self.packs.retain(|p| valid.contains(p));
    }

    pub fn toggle_pack(&mut self, p: Pack) {
        if let Some(i) = self.packs.iter().position(|x| *x == p) {
            self.packs.remove(i);
        } else {
            self.packs.push(p);
            self.packs.sort();
        }
    }

    pub fn toggle_excluded(&mut self, id: &str) {
        if let Some(i) = self.excluded.iter().position(|x| x == id) {
            self.excluded.remove(i);
        } else {
            self.excluded.push(id.to_string());
        }
    }

    /// Keep `order` in step with `players`: drop removed names, append new ones.
    pub fn sync_order(&mut self) -> bool {
        let before = self.order.clone();
        self.order.retain(|n| self.players.contains(n));
        for p in &self.players {
            if !self.order.contains(p) {
                self.order.push(p.clone());
            }
        }
        before != self.order
    }

    pub fn shuffle_order(&mut self, rng: &mut Rng) {
        self.order = random::shuffle_order(&self.players, rng);
    }

    pub fn move_player(&mut self, from: usize, to: usize) {
        if from < self.order.len() && to < self.order.len() && from != to {
            let p = self.order.remove(from);
            self.order.insert(to, p);
        }
    }

    pub fn draw_for(&self, name: &str) -> Option<&Draw> {
        self.draws.iter().find(|(n, _)| n == name).map(|(_, d)| d)
    }

    fn aligned(&self) -> Vec<Draw> {
        self.order.iter().map(|n| self.draw_for(n).cloned().unwrap_or_default()).collect()
    }

    fn store_aligned(&mut self, v: Vec<Draw>) {
        self.draws = self.order.iter().cloned().zip(v).collect();
    }

    /// Draws are complete and consistent with the players and the pool.
    pub fn draws_valid(&self) -> bool {
        let pool = self.pool();
        let ids: Vec<&str> = self.order.iter().filter_map(|n| self.draw_for(n).map(|d| d.0.as_str())).collect();
        let mut uniq = ids.clone();
        uniq.sort_unstable();
        uniq.dedup();
        ids.len() == self.order.len() && uniq.len() == ids.len() && ids.iter().all(|id| pool.contains(id))
    }

    pub fn draw_all(&mut self, rng: &mut Rng) -> Result<(), NotEnoughWonders> {
        let d = random::assign(self.order.len(), &self.pool(), self.side_mode, rng)?;
        self.store_aligned(d);
        self.selected.clear();
        Ok(())
    }

    pub fn redraw_selected(&mut self, rng: &mut Rng) -> Result<(), NotEnoughWonders> {
        let mut cur = self.aligned();
        let idx: Vec<usize> = self.order.iter().enumerate().filter(|(_, n)| self.selected.contains(n)).map(|(i, _)| i).collect();
        random::reroll(&mut cur, &idx, &self.pool(), self.side_mode, rng)?;
        self.store_aligned(cur);
        Ok(())
    }

    pub fn flip_side(&mut self, name: &str) {
        if let Some((_, d)) = self.draws.iter_mut().find(|(n, _)| n == name) {
            d.1 = d.1.flip();
        }
    }

    /// Give `name` the wonder `id`; whoever had it gets `name`'s old wonder.
    pub fn set_wonder(&mut self, name: &str, id: &str) {
        let old = self.draw_for(name).map(|d| d.0.clone());
        if let (Some(old), Some((_, other))) = (old.clone(), self.draws.iter_mut().find(|(n, d)| n != name && d.0 == id)) {
            other.0 = old;
        }
        if let Some((_, d)) = self.draws.iter_mut().find(|(n, _)| n == name) {
            d.0 = id.to_string();
        }
    }

    pub fn toggle_selected(&mut self, name: &str) {
        if let Some(i) = self.selected.iter().position(|n| n == name) {
            self.selected.remove(i);
        } else {
            self.selected.push(name.to_string());
        }
    }

    pub fn to_game(&self, id: String, now: i64) -> Game {
        let seats = self
            .order
            .iter()
            .map(|n| {
                let (wonder, side) = self.draw_for(n).cloned().unwrap_or_default();
                Seat { name: n.clone(), wonder, side }
            })
            .collect();
        Game::new(id, now, self.edition, self.packs.clone(), self.side_mode, seats)
    }
}

#[derive(Clone)]
pub struct ConfirmReq {
    pub message: String,
    pub ok_label: String,
    pub danger: bool,
    pub on_ok: Callback<()>,
}

#[derive(Clone, Copy)]
pub struct Store {
    pub data: RwSignal<AppData>,
    pub draft: RwSignal<Draft>,
    pub loaded: RwSignal<bool>,
    pub lang: Memo<Lang>,
    stack: RwSignal<Vec<Screen>>,
    pub screen: Memo<Screen>,
    guard_armed: StoredValue<bool>,
    native_back: StoredValue<bool>,
    dismiss: StoredValue<Option<Callback<()>>>,
    pub toast: RwSignal<Option<(u32, String)>>,
    pub confirm: RwSignal<Option<ConfirmReq>>,
    save_gen: StoredValue<u32>,
    rng: StoredValue<Rng>,
}

impl Store {
    pub fn new() -> Store {
        let data = RwSignal::new(AppData::default());
        let stack = RwSignal::new(vec![Screen::Home]);
        let store = Store {
            data,
            draft: RwSignal::new(Draft::default()),
            loaded: RwSignal::new(false),
            lang: Memo::new(move |_| data.with(|d| d.settings.lang)),
            stack,
            screen: Memo::new(move |_| stack.with(|s| s.last().cloned().unwrap_or(Screen::Home))),
            guard_armed: StoredValue::new(false),
            native_back: StoredValue::new(false),
            dismiss: StoredValue::new(None),
            toast: RwSignal::new(None),
            confirm: RwSignal::new(None),
            save_gen: StoredValue::new(0),
            rng: StoredValue::new(Rng::new(platform::random_seed())),
        };
        store.load();
        store.autosave();
        store.listen_back_button();
        store
    }

    fn load(self) {
        spawn_local(async move {
            match platform::load().await {
                Ok(Some(json)) => match AppData::from_json(&json) {
                    Ok(d) => {
                        self.draft.set(Draft::from_data(&d));
                        self.data.set(d);
                        self.loaded.set(true);
                    }
                    Err(e) => {
                        // Do not enable saving: that would overwrite the file.
                        leptos::logging::error!("cannot parse saved data: {e}");
                        self.show_toast(format!("Data error: {e}"));
                    }
                },
                Ok(None) => self.loaded.set(true),
                Err(e) => {
                    leptos::logging::error!("cannot load data: {e}");
                    self.show_toast(format!("Load error: {e}"));
                }
            }
        });
    }

    fn autosave(self) {
        Effect::new(move |_| {
            let json = self.data.with(|d| d.to_json());
            if !self.loaded.get_untracked() {
                return;
            }
            let gen = self.save_gen.get_value().wrapping_add(1);
            self.save_gen.set_value(gen);
            set_timeout(
                move || {
                    if self.save_gen.get_value() == gen {
                        spawn_local(async move {
                            if let Err(e) = platform::save(json).await {
                                leptos::logging::error!("save failed: {e}");
                            }
                        });
                    }
                },
                Duration::from_millis(250),
            );
        });
    }

    /// Android back button. Inside Tauri we get it as an event; in a plain
    /// browser we keep one guard entry in the history and react to popstate.
    fn listen_back_button(self) {
        if platform::on_back_button(move || {
            if !self.handle_back() {
                // Nothing left to close: save immediately and leave the app.
                let json = self.data.with_untracked(|d| d.to_json());
                let loaded = self.loaded.get_untracked();
                spawn_local(async move {
                    if loaded {
                        let _ = platform::save(json).await;
                    }
                    platform::exit_app().await;
                });
            }
        }) {
            self.native_back.set_value(true);
            return;
        }
        let handle = window_event_listener(leptos::ev::popstate, move |_| {
            self.guard_armed.set_value(false);
            self.handle_back();
            self.arm_guard();
        });
        std::mem::forget(handle);
    }

    /// Close the top-most sheet/dialog or go one screen back.
    /// Returns false when already on the root screen.
    fn handle_back(self) -> bool {
        if let Some(cb) = self.dismiss.get_value() {
            self.dismiss.set_value(None);
            cb.run(());
            true
        } else if self.confirm.get_untracked().is_some() {
            self.confirm.set(None);
            true
        } else if self.stack.with_untracked(|s| s.len() > 1) {
            self.stack.update(|s| {
                s.pop();
            });
            self.after_nav();
            true
        } else {
            false
        }
    }

    fn arm_guard(self) {
        if self.native_back.get_value() {
            return;
        }
        let needs = self.stack.with_untracked(|s| s.len() > 1) || self.dismiss.with_value(|d| d.is_some());
        if needs && !self.guard_armed.get_value() {
            if let Some(h) = window().history().ok() {
                if h.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", None).is_ok() {
                    self.guard_armed.set_value(true);
                }
            }
        }
    }

    fn after_nav(self) {
        self.arm_guard();
        window().scroll_to_with_x_and_y(0.0, 0.0);
    }

    pub fn t(&self) -> &'static T {
        i18n::t(self.lang.get_untracked())
    }

    pub fn go(&self, s: Screen) {
        self.stack.update(|v| v.push(s));
        self.after_nav();
    }

    pub fn back(&self) {
        self.stack.update(|v| {
            if v.len() > 1 {
                v.pop();
            }
        });
        self.after_nav();
    }

    /// Replace the whole navigation stack.
    pub fn reset(&self, screens: Vec<Screen>) {
        self.stack.set(screens);
        self.after_nav();
    }

    /// Register what the back button should close first (a sheet/modal).
    pub fn set_dismiss(&self, cb: Option<Callback<()>>) {
        self.dismiss.set_value(cb);
        self.arm_guard();
    }

    pub fn show_toast(&self, msg: String) {
        let id = self.toast.get_untracked().map(|t| t.0 + 1).unwrap_or(1);
        self.toast.set(Some((id, msg)));
        let toast = self.toast;
        set_timeout(
            move || {
                if toast.get_untracked().is_some_and(|t| t.0 == id) {
                    toast.set(None);
                }
            },
            Duration::from_millis(3200),
        );
    }

    pub fn ask(&self, message: String, ok_label: &str, danger: bool, on_ok: impl Fn() + Send + Sync + 'static) {
        self.confirm.set(Some(ConfirmReq { message, ok_label: ok_label.to_string(), danger, on_ok: Callback::new(move |_| on_ok()) }));
        self.arm_guard();
    }

    pub fn with_rng<R>(&self, f: impl FnOnce(&mut Rng) -> R) -> R {
        let mut rng = self.rng.get_value();
        let r = f(&mut rng);
        self.rng.set_value(rng);
        r
    }

    pub fn update_game(&self, id: &str, f: impl FnOnce(&mut Game)) {
        self.data.update(|d| {
            if let Some(g) = d.game_mut(id) {
                f(g);
            }
        });
    }

    /// Start a fresh setup, prefilled from the last game's preferences.
    pub fn begin_setup(&self, players: Vec<String>) {
        let mut draft = self.data.with_untracked(Draft::from_data);
        draft.players = players;
        draft.sync_order();
        self.draft.set(draft);
    }

    /// Turn the draft into a saved game and open it.
    pub fn start_game(&self) {
        let now = platform::now_ms();
        let draft = self.draft.get_untracked();
        let id = format!("{now:x}");
        let game = draft.to_game(id.clone(), now);
        self.data.update(|d| {
            d.remember_players(&draft.order);
            d.setup.edition = draft.edition;
            d.setup.packs = draft.packs.clone();
            d.setup.side_mode = draft.side_mode;
            d.setup.excluded_wonders = draft.excluded.clone();
            d.setup.last_players = draft.players.clone();
            d.upsert_game(game);
        });
        self.reset(vec![Screen::Home, Screen::Game(id)]);
    }

    pub fn lang_now(&self) -> Lang {
        self.lang.get_untracked()
    }
}
