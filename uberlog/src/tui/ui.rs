use ratatui::{Frame, layout::{Constraint, Direction, Layout}};

use crate::tui::State;

use super::TuiView;


pub fn render(state: &mut State, frame: &mut Frame) {
    // Depending on the current view allocate some lines on top
    let top_side_lines = match state.view {
        TuiView::Main => 0,
        TuiView::Filters => state.topbar_filter.required_height(),
    };

    // Prepare chunks
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(top_side_lines as u16), // Probes
            Constraint::Min(1),                        // Logs
            Constraint::Length(1),                     // Modal editor
        ])
        .split(frame.area());

    // Render the current view
    match state.view {
        TuiView::Main => {
            frame.render_widget(&mut state.logs, chunks[1]);
            frame.render_widget(&state.command_line, chunks[2]);
        },
        TuiView::Filters => {
            frame.render_widget(&state.topbar_filter, chunks[0]);
            frame.render_widget(&mut state.logs, chunks[1]);
            frame.render_widget(&state.command_line, chunks[2]);
        }
    }
}
