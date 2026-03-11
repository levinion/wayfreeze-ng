use std::rc::Rc;

use anyhow::{Result, anyhow};
use gtk4::{
    ApplicationWindow, EventControllerKey,
    gdk::{Key, Monitor},
    prelude::*,
};
use gtk4_layer_shell::{Edge, Layer, LayerShell};
use libwayshot::WayshotConnection;

use crate::{state::State, util::create_gtk_picture_from_dynamic};

pub struct Window {
    win: Rc<ApplicationWindow>,
    state: Rc<State>,
}

impl Window {
    pub fn new(app: &gtk4::Application, state: Rc<State>) -> Self {
        let win = Rc::new(gtk4::ApplicationWindow::new(app));
        Self { win, state }
    }

    pub fn init(&mut self) {
        self.win.init_layer_shell();
        self.win.set_layer(Layer::Overlay);
        self.win.set_exclusive_zone(-1);
        self.win
            .set_keyboard_mode(gtk4_layer_shell::KeyboardMode::Exclusive);
        let anchors = [
            (Edge::Left, true),
            (Edge::Right, true),
            (Edge::Top, true),
            (Edge::Bottom, true),
        ];
        for (anchor, state) in anchors {
            self.win.set_anchor(anchor, state);
        }
    }

    pub fn load_keyboard_controller(&mut self) {
        let controller = EventControllerKey::new();
        let win = self.win.clone();
        controller.connect_key_pressed(move |_, key, _keycode, _state| match key {
            Key::Escape => {
                win.close();
                gtk4::glib::Propagation::Stop
            }
            _ => gtk4::glib::Propagation::Stop,
        });
        self.win.add_controller(controller);
    }

    pub fn present(&self) {
        self.win.present();
    }

    pub fn update(&mut self, monitor: Monitor) -> Result<()> {
        let conn = WayshotConnection::new()?;
        let output = conn
            .get_all_outputs()
            .iter()
            .find(|output| monitor.connector().as_deref() == Some(&output.name))
            .ok_or(anyhow!("no output"))?;

        let image_buffer = conn.screenshot_single_output(output, false)?;
        let picture = create_gtk_picture_from_dynamic(image_buffer);

        let overlay = gtk4::Overlay::new();

        overlay.add_overlay(&picture);
        self.win.set_child(Some(&overlay));

        Ok(())
    }
}
