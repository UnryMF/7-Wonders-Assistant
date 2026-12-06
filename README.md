# 7 Wonders Assistant

Nieoficjalny pomocnik do gry planszowej **7 Wonders** na Androida, napisany w Rust
([Tauri 2](https://tauri.app) + [Leptos](https://leptos.dev)).

> Pierwsza wersja (Python + Kivy, 2020) jest zachowana w branchu
> [`historical-python-solution`](https://github.com/UnryMF/7-Wonders-Assistant/tree/historical-python-solution).

## Co potrafi

1. **Gracze**: 2–8 osób, podpowiedzi z poprzednich gier, przycisk „skład jak ostatnio”.
2. **Dodatki**: wybór edycji (1. z 2010 r. albo 2. z 2020 r.), dodatków i plansz promo.
   Pula cudów aktualizuje się sama, a pojedyncze cuda można wykluczyć.
   Strony plansz: losowo, losowo wspólna dla stołu, tylko A albo tylko B.
3. **Kolejność**: losowanie miejsc przy stole i ręczna zmiana przez przeciąganie (drag & drop).
   Przy każdym graczu widać jego sąsiadów.
4. **Cuda**: losowanie dla wszystkich albo ponowne losowanie tylko dla zaznaczonych graczy.
   Stronę A/B przełącza się jednym dotknięciem, a cud można też wybrać ręcznie
   (jeśli ma go ktoś inny, gracze się zamieniają).
5. **Rozgrywka**: widok stołu z cudami graczy.
6. **Punktacja**: arkusz końcowy gry kategoria po kategorii albo jako tabela.
   - monety przeliczają się automatycznie (3 monety = 1 pkt), długi z Cities liczą się na minus,
   - kalkulator nauki z symbolami dowolnymi (Gildia Naukowców, Babilon),
   - remisy rozstrzygają monety, zgodnie z zasadami.
7. **Wyniki i historia**: podium, rozkład punktów, rewanż jednym przyciskiem,
   statystyki graczy i cudów.
8. **Eksport CSV**: udostępnianie przez systemowy share sheet (e-mail, Drive, komunikatory)
   albo zapis w folderze *Pobrane*. Separator `;` albo `,` ustawia się w Ustawieniach.

Dane są zapisywane tylko w pamięci telefonu (`data.json` + kopia `data.json.bak`).

### Zawartość gry

| Pakiet | Edycja | Cuda | Kategorie punktów |
|---|---|---|---|
| Podstawka | 1 i 2 | Aleksandria, Babilon, Efez, Giza, Halikarnas, Olimpia, Rodos | militaria, skarbiec, cud, cywilne, handlowe, gildie, nauka |
| Leaders | 1 i 2 | Rzym; Abu Simbel (2. edycja) | przywódcy |
| Cities | 1 i 2 | Petra, Bizancjum | miasta, długi |
| Armada | 1 i 2 | Syrakuzy | konflikty morskie, flota i wyspy |
| Edifice | 1 i 2 | Kartagina, Ur | edifice |
| Wonder Pack | 1 | Abu Simbel (wymaga Leaders), Wielki Mur, Stonehenge, Manneken Pis | – |
| Babel | 1 | – | babel |
| Promo | 1 | Manneken Pis, Catan | – |

## Struktura

```
core/        logika bez zależności od platformy: dane gry, losowanie, punktacja, CSV, statystyki (+ testy)
ui/          front-end Leptos (WASM), budowany przez Trunk
src-tauri/   powłoka Tauri: zapis danych i eksport plików
  gen/android/…/SharePlugin.kt   share sheet i zapis do Pobranych (Kotlin)
design/      ikona aplikacji (SVG)
```

## Budowanie

Wymagania: Rust (z targetami `wasm32-unknown-unknown` i `aarch64-linux-android`),
`cargo install tauri-cli trunk`, JDK 17, Android SDK + NDK
(zmienne `ANDROID_HOME` i `NDK_HOME`).

```sh
cargo test -p wonders-core                     # testy logiki
cd ui && trunk serve                           # UI w przeglądarce: http://127.0.0.1:1420
cargo tauri android dev                        # na podłączonym telefonie / emulatorze
cargo tauri android build --apk --target aarch64   # APK
```

Wydanie podpisanego APK wymaga pliku `src-tauri/gen/android/keystore.properties`
(nie jest w repozytorium):

```properties
storeFile=C:/ścieżka/do/wonders-release.jks
storePassword=…
keyAlias=wonders
keyPassword=…
```

## Licencja

Kod: MIT. Font Cinzel: SIL Open Font License (`ui/assets/fonts/OFL-Cinzel.txt`).
7 Wonders jest znakiem towarowym Repos Production. Ta aplikacja nie jest z nimi związana.
