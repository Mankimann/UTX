# UTX-1 – Notizen

Universeller Werkzeugaufsatz für den Bambu Lab P3C / H3C, primär Fräsen mit eigenem Mini-Motor.
Der Drucker fährt X/Y/Z, das UTX-1 steuert Motor und Werkzeug. Rust + qitech_framework (TUI).

- Anforderungen: `UTX-1 Anforderungen.flowboard.json` (in Flowboard importieren)
- Lauffähiges Beispiel Trait + Fräse + Utx: `beispiel_werkzeug.rs`
  (`rustc --edition 2024 docs/beispiel_werkzeug.rs -o /tmp/w && /tmp/w`)

## struct und impl

Rust hat keine `class`. Stattdessen:

| Java/C++ `class` | Rust |
|---|---|
| Felder | `struct` |
| Methoden | `impl Utx { ... }` |
| `implements Interface` | `impl Machine for Utx { ... }` |

```rust
struct Motor { drehzahl_soll: u32, laeuft: bool }

impl Motor {
    fn new() -> Self { Self { drehzahl_soll: 0, laeuft: false } }   // Motor::new()
    fn starten(&mut self, d: u32) { self.drehzahl_soll = d; self.laeuft = true; }
    fn laeuft(&self) -> bool { self.laeuft }
}
```

| Schreibweise | Bedeutung | Aufruf |
|---|---|---|
| ohne `self` | gehört zum Typ (z. B. Erzeugen) | `Motor::new()` |
| `&self` | nur lesen | `motor.laeuft()` |
| `&mut self` | darf ändern | `motor.starten(12000)` |

## Variablen in einem Trait?

Felder gibt es in Traits nicht. Stattdessen:

1. **Konstante**: `const MAX_RPM: u32 = 10000;` – aber dann geht der Trait **nicht** mit `dyn`.
2. **Getter**: `fn drehzahl(&self) -> u32;` – die Daten stehen im Struct. Der übliche Weg.
3. **Standard-Methode**: `fn laeuft(&self) -> bool { self.drehzahl() > 0 }`

Für austauschbare Werkzeuge (`Box<dyn Werkzeug>`) daher `fn name(&self)` statt `const NAME`.

## act()

Das Framework ruft `act(dt)` jeden Zyklus auf (hier alle 100 ms, `CICLE_PERIOD`) – wie `love.update(dt)`.
Reihenfolge in `impl Machine for Utx`:

1. Sensoren lesen (Strom, Temperatur, Drehzahl)
2. `sicherheit.pruefen()` – Grenzwert überschritten → Not-Stopp
3. `motor.regeln(dt)` – Drehzahl per Rampe zum Sollwert
4. `job.weiter(dt)` – Fortschritt / Restzeit

Das `act(dt)` im `trait Werkzeug` ist das Update des gerade montierten Werkzeugs; `Utx::act` ruft es auf.

## Framework-Muster (aus examples/apps/beckhoff_el3021)

```rust
#[derive(Machine)]
pub struct Utx { /* Measurement<..>, ConfigProperty<..>, ... */ }

impl Machine for Utx {
    fn act(&mut self, dt: Duration) -> ActResult { Ok(()) }
}

impl MachineBuild for Utx {
    #[machine_build(Utx)]
    fn build(ctx: &mut BuildContext) -> BuildResult<Self> {
        let x = ctx.measurement::<...>("name").build()?;   // Name muss im SCHEMA stehen
        Ok(Self { /* ... */ })
    }
}
```

- `Measurement<T>`: Anzeige-Werte (Temperatur, Drehzahl, Fortschritt)
- `StateProperty<T>`: Zustände (Status)
- `ConfigProperty<T>`: Einstellungen (Solldrehzahl, Vorschub)
- `#[derive(Machine)]` gehört über das **struct**, nicht über ein `impl`.

## Code auslagern (Module)

```
src/
├── main.rs        mod motor; mod werkzeug;
├── motor.rs
└── werkzeug/
    ├── mod.rs     pub mod fraese; pub mod laser;
    ├── fraese.rs
    └── laser.rs
```

- `mod motor;` in `main.rs` lädt `src/motor.rs`, `use motor::Motor;` kürzt den Namen ab.
- Alles ist standardmäßig privat → `pub struct`, `pub fn`, `pub feld` für Zugriff von außen.
- Aus anderen Dateien: `use crate::motor::Motor;`
- Dateinamen in Rust klein mit Unterstrich: `machine_utx.rs` statt `MachineUTX.rs`.

## Stats (Felder)

- **Motor**: drehzahl_ist/soll/max, richtung, laeuft, spannung, strom, leistung, pwm,
  temp_motor, temp_treiber, temp_max, last, rampe_ms, betriebsstunden
- **Fraeser**: typ, durchmesser, schneiden, laenge, material_werkzeug, standzeit_min/max
- **Job**: material, vorschub, zustellung, seitliche_zustellung, eintauch_vorschub, tiefe_gesamt,
  spanlast, position, nullpunkt, fortschritt, restzeit_s, datei
- **Sicherheit**: not_aus, ueberlast, ueberhitzt, werkzeug_erkannt, absaugung_an, fehler

Spanlast = Vorschub / (Drehzahl × Schneiden). Strom steigt plötzlich → Fräser klemmt → stoppen.
