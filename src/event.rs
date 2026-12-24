use crate::app::App;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_key_event(app: &mut App, key: KeyEvent) {
    match key.code {
        //Esc & q quits pulse, other key ignored
        KeyCode::Char('q') | KeyCode::Esc => {
            app.quite();
        }

        _ => {}
    }
}


