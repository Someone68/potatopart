use crate::app::App;
use color_eyre::Result;

mod app;
mod partitioning;
mod probe;
mod segs;
mod ui;

fn main() -> Result<()> {
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    compile_error!("ptpart only supports windows and linux.");

    color_eyre::install()?;
    let mut terminal = ratatui::init();
    let app_result = App::new().run(&mut terminal);
    ratatui::restore();
    app_result
}
