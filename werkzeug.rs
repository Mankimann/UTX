use std::time::Duration;

// Constants
const MAX_RPM: u32 =  24000;
const MAX_TEMP: f32 =  70.0F;


pub trait Tool {
    fn name(&self) -> &'static str;
    fn max_rpm(&self) -> u32 {
      MAX_RPM;
    }

    fn diameter(&self) -> u32;
    fn set_diameter(&mut self, rpm: u32);
    fn power(&self) -> f32;
    fn temp(&self) -> f32;

    fn activate(&mut self);
    fn deativate(&mut self);
    fn act(&mut self, dt: Duration);

    fn isRunning(&self) -> bool {
        self.rpm() > 0
    }
    fn isSecure(&self) -> bool {
        self.power() < 3.0 && self.temp() < MAX_TEMP
    }
}

pub struct Tool {
    rpm_ist: u32,
    rpm_soll: u32,
    power: f32,
    temp: f32,
    rampe: f32,
}

impl Fraese {
    pub fn new() -> Self {
        Self { rpm_is: 0, rpm_soll: 0, pwer: 0.0, temp: 20.0, rampe: 8000.0 }
    }
}
impl Tool for Fraese {
    fn name(&self) -> &'static str {
        "Fräse"
    }
    fn max_rpm(&self) -> u32 {
       MAX_RPM;
    }

    fn rpm(&self) -> u32 {
        self.rpm_ist
    }
    fn set_drehzahl(&mut self, rpm: u32) {
        self.rpm_soll = rpm.min(self.max_rpm());
    }
    fn power(&self) -> f32 {
        self.strom
    }
    fn temp(&self) -> f32 {
        self.temp
    }

    fn activate(&mut self) {}
    fn deativate(&mut self) {
        self.rpm_soll = 0;
    }

    fn act(&mut self, dt: Duration) {
        let steps = (self.rampe * dt.as_secs_f32()) as u32;
        if self.rpm_is < self.rpm_soll {
            self.rpm_is = (self.rpm_is + schritt).min(self.rpm_soll);
        } else {
            self.rpm_is = self.rpm_is.saturating_sub(schritt).max(self.rpm_soll);
        }
    }
}
