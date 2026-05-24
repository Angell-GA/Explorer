use std::io::{self, Write};
use std::env;

use crossterm::terminal::{enable_raw_mode, disable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen, Clear, ClearType};
use crossterm::style::{Print, Color, SetForegroundColor};
use crossterm::event::{self, Event::Key, KeyCode};
use crossterm::{execute, queue};
use crossterm::cursor;

pub mod my_directory;

use my_directory::Directory;

// Simple program for browsing files and getting path to them
fn main() -> io::Result<()> {
    let cwd = env::current_dir()?;
    let mut directory = Directory::new(cwd);
    directory.read_content()?;

    let mut out = io::stdout();
    let mut display_error = false;

    enable_raw_mode()?;
    execute!(out, EnterAlternateScreen, cursor::Hide)?;

    loop {
        queue!(out, Clear(ClearType::All), cursor::MoveTo(0,0), SetForegroundColor(Color::White), Print("Directory: "))?;
        queue!(out, Print(directory.path.display()), cursor::MoveToNextLine(1))?;
        queue!(out, Print("Use arrows to navigate and Backspace to switch hidden files"), cursor::MoveToNextLine(1))?;
        queue!(out, Print("ESC to exit"), cursor::MoveToNextLine(1))?;

        if display_error {
            queue!(out, SetForegroundColor(Color::Red), Print("Something went wrong!"), SetForegroundColor(Color::White), cursor::MoveToNextLine(1))?;
            display_error = false;
        }

        if directory.is_before_window() {
            queue!(out, Print("..."), cursor::MoveToNextLine(1))?;
        }

        let window_content = directory.get_window_content();
        for (i, entry) in window_content.iter().enumerate() {
            let entry_display = entry.file_name().unwrap().display();
            if directory.get_cursor() == i {
                queue!(out, SetForegroundColor(Color::White), Print("--> "))?;
            }
            if entry.is_file() {
                queue!(out, SetForegroundColor(Color::Yellow))?;
            }
            else if entry.is_dir() {
                queue!(out, SetForegroundColor(Color::Blue))?;
            }
            queue!(out, Print(entry_display), cursor::MoveToNextLine(1))?;
        }

        if directory.is_after_window() {
            queue!(out, SetForegroundColor(Color::White), Print("..."), cursor::MoveToNextLine(1))?;
        }

        out.flush()?;

        if let Key(pressed_key) = event::read()? {
            match pressed_key.code {
                KeyCode::Left => {
                    if directory.go_up() && directory.read_content().is_err() {
                        display_error = true;
                    }
                }
                KeyCode::Right => {
                    if directory.go_down() && directory.read_content().is_err() {
                        display_error = true;
                    }
                }
                KeyCode::Up => {
                    directory.scroll_up();
                }
                KeyCode::Down => {
                    directory.scroll_down();
                }
                KeyCode::Backspace => {
                    directory.switch_hidden();
                }
                KeyCode::Esc => break,
                _ => ()
            }
        }
    }

    execute!(out, LeaveAlternateScreen, cursor::Show)?;
    disable_raw_mode()?;
    println!("Path: {}", directory.get_current_item().display());

    Ok(())
}