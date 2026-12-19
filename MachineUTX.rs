use crate::machine;
use std::time::Duration;
use qitech_framework::Machine;
use qitech_framework::machine::BuildContext;
use qitech_framework::machine::BuildResult;
use qitech_framework::machine::MachineBuild;

//For more infos pls show in the specs
pub struct Utx {
    modus: Werkzeug,        
    motor: Motor,           
    fraeser: Fraeser,       
    job: Job,             
    secure: Secure
}

pub trait UTXJobs {
    fn start(&mut self, act: bool);
    fn not_stop(&mut self, act: bool);
    fn pause(&mut self, act: bool);
    fn stop(&mut self, act: bool);
}

impl Utx {
    fn new() -> Self {
	Self {tool: Box::new(Fraese::new()), not_stop: false}
    }
    fn changeTool(&mut self, w: Werkzeug);
    fn not_stop(&mut self);
    fn status(&self) -> Status;
}

#[derive(machine)]
impl UTXMachine for Utx {
    
    
}

/*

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
*/
