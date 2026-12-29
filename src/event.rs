use crate::app::{App, AppView};
use crossterm::event::{
    KeyCode::self,
    KeyEvent,
};

pub fn handle_key_event(app: &mut App, key: KeyEvent) {
    // Handle termination confirmation first.
    if app.pending_kill_pid.is_some() {
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                app.confirm_termination();
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                app.cancel_termination();
                app.status_message = Some("Termination cancelled".to_string());
            }

            _ => {}
        }

        return;
    }

    // serch mode receives normal text input.

    if app.is_searching {
        match key.code {
            KeyCode::Esc => app.clear_search(),
            KeyCode::Enter => app.is_searching = false,
            KeyCode::Backspace => app.remove_search_character(),
            KeyCode::Char(character) => app.update_search(character),
            _ => {}
        }

        return;
    }

    match key.code {
        KeyCode::Char('q') => app.quite(),

        KeyCode::Tab => {
            app.view = match app.view {
                AppView::Dashboard => AppView::Processes,
                AppView::Processes => AppView::Disks,
                AppView::Disks => AppView::Network,
                AppView::Network => AppView::Dashboard,
            }
        }

        KeyCode::Esc => {
            app.view = AppView::Dashboard;
        }

        KeyCode::Up => {
            if app.view == AppView::Processes {
                app.move_section(-1);
            }
        }

        KeyCode::Down => {
            if app.view == AppView::Processes {
                app.move_section(1);
            }
        }

        KeyCode::Home => {
            app.selected_index = 0;
        }

        KeyCode::Char('/') => {
            if app.view == AppView::Processes {
                app.is_searching = true;
            }
        }

        KeyCode::Char('s') => {
            if app.view == AppView::Processes {
                app.cycle_sort();
            }
        }

        KeyCode::Char('k') => {
            if app.view == AppView::Processes {
                app.request_termination();
            }
        }

        KeyCode::Char('d') => {
            app.view == AppView::Disks;
        }

        KeyCode::Char('n') => {
            app.view = AppView::Network;
        }

        KeyCode::Char('p') => {
            app.view = AppView::Processes;
        }

        KeyCode::Char('1') => {
            app.view = AppView::Dashboard;
        }

        _ => {}
    }
}
