use std::time::Duration;

pub trait Werkzeug {
    fn name(&self) -> &'static str;
    fn max_rpm(&self) -> u32 {
        10000
    }

    fn drehzahl(&self) -> u32;
    fn set_drehzahl(&mut self, rpm: u32);
    fn strom(&self) -> f32;
    fn temp(&self) -> f32;

    fn aktivieren(&mut self);
    fn deaktivieren(&mut self);
    fn act(&mut self, dt: Duration);

    fn laeuft(&self) -> bool {
        self.drehzahl() > 0
    }
    fn sicher(&self) -> bool {
        self.strom() < 3.0 && self.temp() < 70.0
    }
}

pub struct Fraese {
    rpm_ist: u32,
    rpm_soll: u32,
    strom: f32,
    temp: f32,
    rampe: f32,
}

impl Fraese {
    pub fn new() -> Self {
        Self { rpm_ist: 0, rpm_soll: 0, strom: 0.0, temp: 20.0, rampe: 8000.0 }
    }
}

impl Werkzeug for Fraese {
    fn name(&self) -> &'static str {
        "Fräse"
    }
    fn max_rpm(&self) -> u32 {
        24000
    }

    fn drehzahl(&self) -> u32 {
        self.rpm_ist
    }
    fn set_drehzahl(&mut self, rpm: u32) {
        self.rpm_soll = rpm.min(self.max_rpm());
    }
    fn strom(&self) -> f32 {
        self.strom
    }
    fn temp(&self) -> f32 {
        self.temp
    }

    fn aktivieren(&mut self) {}
    fn deaktivieren(&mut self) {
        self.rpm_soll = 0;
    }

    fn act(&mut self, dt: Duration) {
        let schritt = (self.rampe * dt.as_secs_f32()) as u32;
        if self.rpm_ist < self.rpm_soll {
            self.rpm_ist = (self.rpm_ist + schritt).min(self.rpm_soll);
        } else {
            self.rpm_ist = self.rpm_ist.saturating_sub(schritt).max(self.rpm_soll);
        }
    }
}

pub struct Utx {
    werkzeug: Box<dyn Werkzeug>,
    not_aus: bool,
}

impl Utx {
    pub fn new() -> Self {
        Self { werkzeug: Box::new(Fraese::new()), not_aus: false }
    }

    pub fn werkzeug_wechseln(&mut self, neu: Box<dyn Werkzeug>) {
        self.werkzeug.deaktivieren();
        self.werkzeug = neu;
        self.werkzeug.aktivieren();
    }

    pub fn not_stopp(&mut self) {
        self.not_aus = true;
        self.werkzeug.deaktivieren();
    }

    pub fn act(&mut self, dt: Duration) {
        if !self.werkzeug.sicher() {
            self.not_stopp();
        }
        self.werkzeug.act(dt);
    }
}

fn main() {
    let mut utx = Utx::new();
    utx.werkzeug.set_drehzahl(12000);
    for _ in 0..20 {
        utx.act(Duration::from_millis(100));
    }
    println!("{}: {} U/min, läuft: {}", utx.werkzeug.name(), utx.werkzeug.drehzahl(), utx.werkzeug.laeuft());
}
