use crate::state::State;
use crate::window::Window;
use anyhow::Result;
use gtk4::gio::ApplicationFlags;
use gtk4::prelude::*;
use std::rc::Rc;

pub struct Application {
    app: gtk4::Application,
    state: Rc<State>,
}

impl Application {
    pub fn new(state: State) -> Self {
        let app = gtk4::Application::new(
            Some("de.levinion.wayfreeze-ng"),
            ApplicationFlags::default(),
        );
        Self {
            app,
            state: Rc::new(state),
        }
    }

    pub fn run(&self) {
        let state = self.state.clone();
        self.app.connect_activate(move |app| {
            let display = gtk4::gdk::Display::default().expect("no display");
            let monitors = display.monitors();
            for monitor in &monitors {
                let f = || -> Result<()> {
                    let monitor = monitor?
                        .dynamic_cast::<gtk4::gdk::Monitor>()
                        .expect("could not cast object as monitor");
                    let mut win = Window::new(app, state.clone());
                    win.init();
                    win.load_keyboard_controller();
                    win.present();
                    win.update(monitor)?;
                    Ok(())
                };
                if let Err(err) = f() {
                    eprintln!("{}", err);
                    app.quit();
                }
            }
        });
        self.app.run();
    }
}
