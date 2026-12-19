enum Werkzeug {
    Fraese,
    Laser,
    Stift,
    Messer,       // Schneideplotter
    Leer,
}

struct Motor {
    // Drehzahl
    drehzahl_ist: u32,       // U/min
    drehzahl_soll: u32,
    drehzahl_max: u32,
    richtung: Richtung,      // enum: Rechts, Links
    laeuft: bool,

    // Elektrik
    spannung: f32,           // V
    strom: f32,              // A
    leistung: f32,           // W
    pwm: u8,                 // 0–100 %, Ansteuerung

    // Temperatur & Last
    temp_motor: f32,         // °C
    temp_treiber: f32,       // °C
    temp_max: f32,           // Abschaltgrenze
    last: u8,                // 0–100 %, aus dem Strom berechnet

    // Hochlaufen
    rampe_ms: u32,           // Zeit bis zur Solldrehzahl

    // Wartung
    betriebsstunden: f32,
}

struct Fraeser {
    typ: FraeserTyp,         // enum: Schaft, Kugel, VNut, Gravur, Bohrer
    durchmesser: f32,        // mm
    schneiden: u8,           // Anzahl Schneiden
    laenge: f32,             // mm, Ausspannlänge
    material_werkzeug: String, // HSS, Hartmetall
    standzeit_min: f32,      // wie lange er schon gefräst hat
    standzeit_max: f32,      // dann wechseln
}

struct Job {
    material: String,        // Holz, Alu, Acryl, PCB …

    // Fräsparameter
    vorschub: f32,           // mm/min
    zustellung: f32,         // mm pro Durchgang (Tiefe)
    seitliche_zustellung: f32, // mm (Stepover)
    eintauch_vorschub: f32,  // mm/min für Z nach unten
    tiefe_gesamt: f32,       // mm
    spanlast: f32,           // mm pro Zahn, berechnet

    // Position & Nullpunkt
    position: [f32; 3],      // X, Y, Z
    nullpunkt: [f32; 3],     // Werkstück-Nullpunkt

    // Fortschritt
    fortschritt: u8,         // %
    restzeit_s: u32,
    datei: String,           // G-Code
}

struct Sicherheit {
    not_aus: bool,
    ueberlast: bool,         // Strom zu hoch → Fräser klemmt
    ueberhitzt: bool,
    werkzeug_erkannt: bool,  // ist überhaupt was montiert?
    absaugung_an: bool,
    fehler: Option<u32>,
}
