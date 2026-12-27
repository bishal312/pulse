//! Pulse: a terminal system monitor build with Ratatui.
// main.rs will starts pulse and runs the pulse and runs the application loop.

mod app;
mod event;
mod system;
mod ui;
mod process_ui;

use std::{
    io,
    time::{Duration, Instant},
};

use app::App;
use color_eyre::eyre::Result;
use crossterm::event::{self as ct_event, Event, KeyEventKind};

fn main() -> Result<()> {
    color_eyre::install()?;

    ratatui::run(|mut terminal| -> io::Result<()> {
        let mut app = App::new().map_err(io::Error::other)?;

        let tick_rate = Duration::from_millis(250);
        let mut last_tick = Instant::now();

        loop {
            // Draw the interface.
            terminal.draw(|frame| {
                ui::render(frame, &app);
            })?;

            // wait for keyboard events, but don't block forever.
            let timeout = tick_rate.saturating_sub(last_tick.elapsed());

            if ct_event::poll(timeout)? {
                if let Event::Key(key) = ct_event::read()? {
                    if key.kind == KeyEventKind::Press {
                        event::handle_key_event(&mut app, key);
                    }
                }
            }

            // update application state peridically.
            if last_tick.elapsed() >= tick_rate {
                app.on_tick();
                last_tick = Instant::now();
            }

            if app.should_quite {
                break;
            }
        }
        Ok(())
    })?;

    Ok(())
}
