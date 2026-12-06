use leptos::prelude::*;

use crate::components::{ConfirmHost, ToastHost};
use crate::screens::*;
use crate::state::{Screen, Store};

#[component]
pub fn App() -> impl IntoView {
    let store = Store::new();
    provide_context(store);

    // Re-render the screen only when the screen or the language changes;
    // everything else updates through fine-grained signals inside screens.
    let current = move || {
        let screen = store.screen.get();
        let _lang = store.lang.get();
        untrack(move || match screen {
            Screen::Home => view! { <Home/> }.into_any(),
            Screen::Players => view! { <PlayersStep/> }.into_any(),
            Screen::Packs => view! { <PacksStep/> }.into_any(),
            Screen::Order => view! { <OrderStep/> }.into_any(),
            Screen::Wonders => view! { <WondersStep/> }.into_any(),
            Screen::Game(id) => view! { <GameTable id/> }.into_any(),
            Screen::Score(id) => view! { <ScoreSheet id/> }.into_any(),
            Screen::Results(id) => view! { <Results id/> }.into_any(),
            Screen::History => view! { <History/> }.into_any(),
            Screen::Stats => view! { <Stats/> }.into_any(),
            Screen::Settings => view! { <SettingsScreen/> }.into_any(),
        })
    };

    view! {
        <div class="app">
            {current}
            <ToastHost/>
            <ConfirmHost/>
        </div>
    }
}
