mod state;
mod ui;
mod widgets;

pub use state::*;
use tracing::{debug, error, info};
use ubercore::commander::{Command, Event};
use thiserror::Error as ThisError;

use ratatui::backend::Backend;
use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::event::{DisableMouseCapture, EnableMouseCapture, KeyCode};
use ratatui::crossterm::terminal::{self, EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::Terminal;

use std::{io, panic};

/// Custom error type.
#[derive(Debug, ThisError)]
pub enum TuiError {
    /// Error that may occur during I/O operations.
    #[error("IO error: `{0}`")]
    IoError(#[from] std::io::Error),
    /// Error that may occur while receiving messages from the channel.
    #[error("Channel receive error: `{0}`")]
    ChannelReceiveError(#[from] std::sync::mpsc::RecvError),
}

/// Representation of a terminal user interface.
///
/// It is responsible for setting up the terminal,
/// initializing the interface and handling the draw events.
pub struct Tui<B: Backend> {
    /// Interface to the Terminal.
    terminal: Terminal<B>,
    /// Application state shared with the UI renderer.
    state: State,
}

impl<B> Tui<B>
where
    B: Backend,
    TuiError: From<B::Error>,
{
    /// Constructs a new instance of [`Tui`].
    pub fn new(terminal: Terminal<B>, state: State) -> Self {
        Self {
            terminal,
            state,
        }
    }

    /// Initializes the terminal interface.
    ///
    /// Enables raw mode and sets terminal properties.
    /// Shamelessly copy/pasted from Binsider
    pub fn init(&mut self) -> Result<(), TuiError> {
        terminal::enable_raw_mode()?;
        ratatui::crossterm::execute!(io::stdout(), EnterAlternateScreen, EnableMouseCapture)?;
        panic::set_hook(Box::new(move |panic| {
            Self::reset().expect("failed to reset the terminal");
            better_panic::Settings::auto()
                .most_recent_first(false)
                .lineno_suffix(true)
                .create_panic_handler()(panic);
            std::process::exit(1);
        }));
        self.terminal.hide_cursor()?;
        self.terminal.clear()?;
        Ok(())
    }

    /// Reset the terminal interface.
    ///
    /// Disables raw mode and reverts terminal properties. Used both for
    /// normal exit and as a panic handler to avoid leaving the terminal
    /// in a broken state.
    pub fn reset() -> Result<(), TuiError> {
        terminal::disable_raw_mode()?;
        ratatui::crossterm::execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture, Show)?;
        Ok(())
    }

    /// Exits the terminal interface cleanly.
    ///
    /// Delegates to [`Self::reset`] and then restores the cursor via the
    /// owned terminal handle.
    pub fn exit(&mut self) -> Result<(), TuiError> {
        Self::reset()?;
        self.terminal.show_cursor()?;
        Ok(())
    }

    /// Draw the terminal interface by rendering the widgets.
    pub fn draw(&mut self) -> Result<(), TuiError> {
        self.terminal.draw(|frame| ui::render(&mut self.state, frame))?;
        Ok(())
    }

    /// Converts a pressed key into a command depending on the active view.
    ///
    /// Hierarchy:
    /// - Input mode: process as raw characters
    /// - Global commands
    /// - View related commands
    fn process_key(&mut self, key: KeyCode) {

        match self.state.input_mode {
            InputModeKind::Normal => {
                match self.state.view {
                    TuiView::Main => {
                        match key {
                            // LogList related keybindings
                            KeyCode::Up => self.state.logs.scroll_line_up(),
                            KeyCode::PageUp => self.state.logs.scroll_page_up(),
                            KeyCode::Down => self.state.logs.scroll_line_down(),
                            KeyCode::PageDown => self.state.logs.scroll_page_down(),
                            KeyCode::Char('G') => self.state.logs.scroll_to_bottom(),
                            KeyCode::End => self.state.logs.scroll_to_bottom(),
                            KeyCode::Char('g') => self.state.logs.scroll_to_top(),
                            KeyCode::Home => self.state.logs.scroll_to_top(),
                            KeyCode::Char('C') => self.state.logs.clear(),
                            // Enter input mode
                            KeyCode::Char(':') => {
                                self.state.input_mode = InputModeKind::Instruction;
                                self.state.command_line.append_char(':');
                            },
                            // Enter search mode
                            KeyCode::Char('/') => {
                                self.state.input_mode = InputModeKind::Search;
                                self.state.command_line.append_char('/');
                            },
                            KeyCode::Char('n') => self.state.logs.search_next(self.state.search_term.as_str()),
                            KeyCode::Char('N') => self.state.logs.search_prev(self.state.search_term.as_str()),
                            // Cycle timestamp view
                            KeyCode::Char('t') => self.state.logs.next_timestamp_view(),
                            // Cycle log source view
                            KeyCode::Char('s') => self.state.logs.next_log_source_view(),
                            // Enter Filter view
                            KeyCode::Char('F') => self.state.view = TuiView::Filters,
                            // Exit the program
                            KeyCode::Char('q') => self.state.running = false,
                            _ => (),
                        }
                    },
                    TuiView::Filters => {
                        match key {
                            // Select a filter
                            KeyCode::Up => self.state.topbar_filter.up(),
                            KeyCode::Down => self.state.topbar_filter.down(),
                            // Delete a filter
                            KeyCode::Char('d') => {
                                let idx = self.state.topbar_filter.get_selected_idx();
                                if let Err(e) = self.state.command_sender.send(Command::RemoveFilter(idx)) {
                                    error!("Channel error: {e}");
                                }
                            }
                            // Go back
                            KeyCode::Esc | KeyCode::Char('q') => self.state.view = TuiView::Main,
                            _ => (),
                        }
                    }
                };
            },
            InputModeKind::Instruction => {
                match key {
                    KeyCode::Char(c) => self.state.command_line.append_char(c),
                    KeyCode::Backspace => self.state.command_line.delete_char(),
                    KeyCode::Enter => {
                        let instruction = self.state.command_line.take_instruction();
                        if let Err(e) = self.state.command_sender.send(Command::ProcessInstruction(instruction)) {
                            error!("Channel error: {e}");
                        }
                        self.state.input_mode = InputModeKind::Normal;
                    },
                    KeyCode::Esc => {
                        self.state.command_line.take_instruction();
                        self.state.input_mode = InputModeKind::Normal;
                    }
                    _ => (),
                }
            },
            InputModeKind::Search => {
                match key {
                    KeyCode::Char(c) => self.state.command_line.append_char(c),
                    KeyCode::Backspace => self.state.command_line.delete_char(),
                    KeyCode::Enter => {
                        self.state.search_term = self.state.command_line.take_instruction();
                        if self.state.search_term.len() > 0 {
                            self.state.search_term.remove(0);
                        }
                        self.state.logs.search_next(self.state.search_term.as_str());
                        self.state.input_mode = InputModeKind::Normal;
                    },
                    KeyCode::Esc => {
                        self.state.command_line.take_instruction();
                        self.state.input_mode = InputModeKind::Normal;
                    }
                    _ => (),
                }
            },
        };
    }

    /// Run the main event loop until the application is stopped.
    ///
    /// Blocks until [`State::running`] is set to `false`, processing each
    /// [`Event`] from the commander as it arrives.
    pub fn processing_loop(&mut self) -> Result<(), TuiError> {
        while self.state.running {
            let cmd = self.state.next()?;

            debug!("Received.. {:?}", cmd);
            match cmd {
                Event::Tick => self.draw()?,
                Event::Key(key_event) => self.process_key(key_event.code),
                Event::Mouse(_) => {}
                Event::Resize(_, _) => {}
                Event::AppendLog(log_message) => self.state.logs.append(log_message),
                Event::RefreshFilters(log_filters) => self.state.topbar_filter.set_filters(log_filters),
                Event::RefreshLogs(log_messages) => self.state.logs.refresh(log_messages),
                Event::Notification(msg) => info!("Received message <{msg}>"),
            }
        }

        Ok(())
    }
}
