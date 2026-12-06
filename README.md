# 7 Wonders Assistant

An unofficial companion app for the **7 Wonders** board game on Android, written in Rust
([Tauri 2](https://tauri.app) + [Leptos](https://leptos.dev)).

> The first version (Python + Kivy, 2020) is kept in the
> [`historical-python-solution`](https://github.com/UnryMF/7-Wonders-Assistant/tree/historical-python-solution) branch.

## Features

1. **Players**: 2–8 people, suggestions from earlier games and a "same as last time" button.
2. **Expansions**: pick the edition (1st from 2010 or 2nd from 2020), expansions and promo boards.
   The wonder pool updates automatically, and single wonders can be left out.
   Board sides: random per player, random shared by the table, A only or B only.
3. **Seating**: random seating order, rearranged by drag and drop. Each player's neighbours are shown.
4. **Wonders**: draw for everyone, or re-draw only for selected players.
   One tap flips the A/B side, and a wonder can also be picked by hand
   (if someone else has it, the two players swap).
5. **Game**: a table view showing every player's wonder.
6. **Scoring**: the end-of-game score sheet, one category at a time or as a table.
   - coins convert to points automatically (3 coins = 1 point) and Cities debt counts as negative,
   - a science calculator that handles wild symbols (Scientists Guild, Babylon),
   - ties are broken by coins, as in the rules.
7. **Results and history**: a podium, a per-category breakdown, one-tap rematch,
   and player and wonder statistics.
8. **CSV export**: through the Android share sheet (e-mail, Drive, messengers) or saved to
   *Downloads*. Choose `;` or `,` as the separator in Settings.

The UI is available in Polish and English. Data is stored only on the phone
(`data.json` plus a `data.json.bak` backup).

### Game content

| Pack | Edition | Wonders | Score categories |
|---|---|---|---|
| Base game | 1 & 2 | Alexandria, Babylon, Ephesus, Giza, Halicarnassus, Olympia, Rhodes | military, treasury, wonder, civilian, commercial, guilds, science |
| Leaders | 1 & 2 | Roma; Abu Simbel (2nd edition) | leaders |
| Cities | 1 & 2 | Petra, Byzantium | cities, debt |
| Armada | 1 & 2 | Siracusa | naval conflicts, fleet & islands |
| Edifice | 1 & 2 | Carthage, Ur | edifice |
| Wonder Pack | 1 | Abu Simbel (needs Leaders), Great Wall, Stonehenge, Manneken Pis | – |
| Babel | 1 | – | babel |
| Promo | 1 | Manneken Pis, Catan | – |

## Project layout

```
core/        platform-independent logic: game data, randomizer, scoring, CSV, stats (+ tests)
ui/          Leptos front-end (WebAssembly), built with Trunk
src-tauri/   Tauri shell: on-device storage and file export
  gen/android/…/SharePlugin.kt   share sheet and Downloads export (Kotlin)
design/      app icon (SVG)
```

## Building

Requirements:
- Rust with the `wasm32-unknown-unknown` and `aarch64-linux-android` targets
  (add `x86_64-linux-android` for the emulator)
- `cargo install tauri-cli trunk`
- JDK 17
- Android SDK and NDK, with the `ANDROID_HOME` and `NDK_HOME` environment variables set

```sh
cargo test -p wonders-core                         # logic tests
cd ui && trunk serve                               # UI in a browser: http://127.0.0.1:1420
cargo tauri android dev                            # on a connected phone or emulator
cargo tauri android build --apk --target aarch64   # release APK
```

The APK is written to
`src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`.

### Release signing

A release APK must be signed, or Android will not install it. Create a keystore once
and keep it out of git:

```sh
keytool -genkeypair -v -keystore wonders-release.jks -alias wonders -keyalg RSA -keysize 2048 -validity 10000
```

Then create `src-tauri/gen/android/keystore.properties` (it is gitignored):

```properties
storeFile=C:/path/to/wonders-release.jks
storePassword=…
keyAlias=wonders
keyPassword=…
```

Every future update has to be signed with the same key. Without it, Android refuses
to update the installed app, and reinstalling it erases the saved game history.
Back up both files.

## Licence

Code: MIT. Cinzel font: SIL Open Font License (`ui/assets/fonts/OFL-Cinzel.txt`).
7 Wonders is a trademark of Repos Production. This app is not affiliated with them.
