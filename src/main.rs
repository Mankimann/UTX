use std::{thread, time::Duration};

use qitech_framework::{runtime::{Runtime, RuntimeConfiguration}, session};
use qitech_framework_tui::{Tui, TuiConfiguration};
//use qitech_framework::Machine;
//use qitech_framework::machine::BuildContext;
//use qitech_framework::machine::BuildResult;
//use qitech_framework::machine::MachineBuild;
//use qitech_framework::machine_build;

const CICLE_PERIOD: u64 = 100;




#[tokio::main]
async fn main() {

    
    let config = RuntimeConfiguration::new()
        .cycle_period(Duration::from_millis(CICLE_PERIOD));

    let (session_runtime, session_tui) = session::mpsc(64);
    thread::spawn(move || {
        let rt = Runtime::init(config, session_runtime).expect("failed to create the main runtime");
        rt.run().expect("Runtime failed");
    });

    let ui_config = TuiConfiguration::new()
        .refresh_rate(Duration::from_secs_f64(1.0 / 60.0));

    let app = Tui::create(ui_config).expect("tui error");

    app.run(session_tui).await.expect("failed to run the tui");

    println!("Hello World!");
    
}
