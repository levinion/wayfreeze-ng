#[link(name = "gtk4-layer-shell")]
#[link(name = "wayland-client")]
unsafe extern "C" {}

mod app;
mod state;
mod util;
mod window;

use crate::state::State;
use anyhow::Result;

fn main() -> Result<()> {
    let state = State::new()?;
    let app = app::Application::new(state);
    app.run();
    Ok(())
}
