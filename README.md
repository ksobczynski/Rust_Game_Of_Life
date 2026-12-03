# Automaty komórkowe w Rust

Framework do symulacji automatów komórkowych, generyczny względem typu komórki
i reguły, wraz z aplikacją terminalową (zwykłe wypisywanie albo interfejs TUI).

## Uruchomienie

```
cargo run -- [OPCJE]
```

| Opcja | Opis | Domyślnie |
| --- | --- | --- |
| `-r, --rule` | automat: `life`, `brians-brain`, `langton`, `wire` | `life` |
| `--pattern <PLIK>` | plik ze wzorcem; bez niego siatka jest losowa | brak |
| `-w, --width` / `-H, --height` | rozmiar siatki | 40 × 40 |
| `-e, --edge` | tryb krawędzi: `dead` lub `wrap` (torus) | `dead` |
| `-i, --iter` | liczba kroków (tryb bez TUI) | 25 |
| `-d, --delay` | opóźnienie między klatkami w ms | 25 |
| `-p, --probability` | szansa, że losowa komórka nie będzie pusta (0.0–1.0) | 0.3 |
| `--colour` | kolorowe wypisywanie | wyłączone |
| `--tui` | interfejs TUI (ratatui + crossterm) | wyłączone |

Przykłady:

```
cargo run -- -r life --pattern patterns/life/life_glider.txt -e wrap -w 20 -H 20 -i 100 -d 100
cargo run -- -r wire --pattern patterns/wireworld/wire_clock.txt -w 30 -H 5 --tui
cargo run -- -r brians-brain -p 0.2 --colour
```

## Struktura projektu

Projekt jest podzielony na bibliotekę (moduły zadeklarowane w `lib.rs`)
i część użytkową (`main.rs` + `tui.rs`).

### Biblioteka

- `model/` – Zbiór generyków:
    - `cell.rs` – cecha `Cell` opisuje stan komórki zamiana na znak i ze znaku, lista wszystkich stanów, kolorowy znak.
    - `neighbourhood.rs` – enum `Neighbourhood` (`Moore`, `VonNeumann`) zwracający
    typy sąsiedztwa.
    - `rule.rs` – cecha `Rule<C: Cell>`: następny stan komórki i używane sąsiedztwo.
    - `grid.rs` – `Grid<C>` i `EdgeMode` (`Dead`, `Wrap`): odczyt/zapis komórek, obliczanie pokolenia, wklejanie mniejszej siatki, `Display`.
    - `sim.rs` – `Simulation<C, R>`: siatka, reguła i licznik pokoleń.
- `games/` – konkretne automaty, każdy z własnym typem komórki (enum) i regułą:
`game_of_life.rs`, `brians_brain.rs`, `langtons_ant.rs`, `wireworld.rs`.
- `parser.rs` – parsowanie tekstu do siatki, wczytywanie wzorca z pliku
i umieszczanie go na środku, losowe wypełnianie siatki.
- `error.rs` – enum `Error` (thiserror): `OutOfBounds`, `DifferentWidths`,
`UnknownChar`, `EmptyText`, `NotEnoughSpace`, `Io`, `InvalidSize`.
- `app.rs` – stan aplikacji TUI.

### Część użytkowa

- `main.rs` – parsowanie argumentów (clap), wybór automatu, pętla wypisująca
siatkę, wypisywanie błędów.
- `tui.rs` – rysowanie i obsługa klawiszy w trybie `-tui`.

### Pozostałe

- `patterns/` – przykładowe wzorce (`life/`, `brain/`, `langton/`, `wireworld/`).
- `tests/cli.rs` – testy uruchamiające gotowy program.

## Kolejność sąsiadów

Sąsiedzi przekazywani do `Rule::get_next_state` są w kolejności:
N, E, S, W, a dla sąsiedztwa Moore'a dodatkowo NE, SE, SW, NW.
Układ współrzędnych: (0, 0) to lewy górny róg, `y` rośnie w dół.

## Automaty i symbole

| Automat | Symbole |
| --- | --- |
| Gra w życie | `.` martwa, `#` żywa |
| Brian's Brain | `.` wyłączona, `#` włączona, `o` umierająca |
| Mrówka Langtona | `.` biała, `#` czarna; `^ > v <` mrówka na białej; `U R D L` mrówka na czarnej |
| Wireworld | `.` pusta, `#` przewodnik, `h` głowa elektronu, `t` ogon elektronu |

### Wireworld (dodatkowy automat)

Automat o czterech stanach, sąsiedztwo Moore'a, symulujący przepływ sygnału
w przewodach:

- pusta komórka zawsze pozostaje pusta,
- głowa elektronu (`h`) staje się ogonem (`t`),
- ogon (`t`) staje się z powrotem przewodnikiem (`#`),
- przewodnik (`#`) staje się głową, jeśli dokładnie 1 lub 2 sąsiadów to głowy.

Reguły nie da się zapisać jako napisu B/S, bo zależy od czterech różnych stanów,
a nie tylko od liczby „żywych” sąsiadów.

Wzorzec `patterns/wireworld/wire_clock.txt` to **zegar**: elektron krąży w zamkniętej
pętli z 10 komórek i co 10 pokoleń wysyła impuls w długi przewód.

## Funkcjonalności nieopisane w poleceniu

- `-probability` – sterowanie gęstością losowej siatki.
- `-colour` – kolorowanie także w trybie bez TUI; kolory pochodzą z biblioteki
crossterm (`crossterm::style`).
- Przełączanie stanu komórki w TUI przechodzi cyklicznie przez wszystkie stany
danego automatu (domyślna metoda `Cell::next_state`), więc działa dla każdego
automatu bez dodatkowego kodu.
- Mrówka Langtona: gdy dwie mrówki chcą wejść na tę samą komórkę, wygrywa ta
z pierwszego sąsiada w kolejności N, E, S, W.

## TUI – sterowanie

| Klawisz | Akcja |
| --- | --- |
| spacja | pauza / wznowienie |
| enter | jeden krok |
| ← / → | wolniej / szybciej (×0.25 – ×4) |
| w a s d | ruch kursora |
| e | zmiana stanu komórki pod kursorem |
| q | wyjście |

## Ulubiony moduł

**`langtons_ant.rs`** – Podoba mi sie na jaki pomysł wpadłem z rozwiązaniem problemu wielostanowości i kierunku mrówki.

## Testy

```
cargo test
```

Testy są w każdym module (`#[cfg(test)]`) oraz w `tests/cli.rs`. Obejmują
każdy automat, oba tryby krawędzi i każdy wariant `Error`.