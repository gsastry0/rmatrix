use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{poll, read, Event, KeyCode, KeyEvent},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor, Attribute, SetAttribute},
    terminal::{
        disable_raw_mode, enable_raw_mode, size, Clear, ClearType, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};
use std::io::{self, stdout, Write};
use std::time::Duration;

use crate::cli::MatrixColor;

pub struct Terminal {
    width: u16,
    height: u16,
}

impl Terminal {
    pub fn new() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(stdout(), EnterAlternateScreen, Hide)?;
        
        let (width, height) = size()?;
        
        Ok(Self { width, height })
    }

    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }

    pub fn clear(&self) -> io::Result<()> {
        execute!(stdout(), Clear(ClearType::All))
    }

    pub fn flush(&self) -> io::Result<()> {
        stdout().flush()
    }

    pub fn check_resize(&mut self) -> io::Result<bool> {
        let (new_width, new_height) = size()?;
        if new_width != self.width || new_height != self.height {
            self.width = new_width;
            self.height = new_height;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn draw_char(&self, x: u16, y: u16, ch: char, color: MatrixColor, bold: bool) -> io::Result<()> {
        let crossterm_color = match color {
            MatrixColor::Black => Color::Black,
            MatrixColor::Red => Color::Red,
            MatrixColor::Green => Color::Green,
            MatrixColor::Yellow => Color::Yellow,
            MatrixColor::Blue => Color::Blue,
            MatrixColor::Magenta => Color::Magenta,
            MatrixColor::Cyan => Color::Cyan,
            MatrixColor::White => Color::White,
        };

        execute!(stdout(), MoveTo(x, y))?;
        
        if bold {
            execute!(stdout(), SetAttribute(Attribute::Bold))?;
        }
        
        execute!(
            stdout(),
            SetForegroundColor(crossterm_color),
            Print(ch),
            ResetColor
        )?;

        if bold {
            execute!(stdout(), SetAttribute(Attribute::Reset))?;
        }

        Ok(())
    }

    pub fn draw_message(&self, message: &str) -> io::Result<()> {
        let msg_x = (self.width.saturating_sub(message.len() as u16)) / 2;
        let msg_y = self.height / 2;

        // Draw background spaces
        for i in 0..message.len() + 4 {
            execute!(stdout(), MoveTo(msg_x.saturating_sub(2) + i as u16, msg_y.saturating_sub(1)))?;
            execute!(stdout(), Print(' '))?;
            execute!(stdout(), MoveTo(msg_x.saturating_sub(2) + i as u16, msg_y))?;
            execute!(stdout(), Print(' '))?;
            execute!(stdout(), MoveTo(msg_x.saturating_sub(2) + i as u16, msg_y + 1))?;
            execute!(stdout(), Print(' '))?;
        }

        // Draw message
        execute!(stdout(), MoveTo(msg_x, msg_y))?;
        execute!(stdout(), Print(format!("  {}  ", message)))?;

        Ok(())
    }

    pub fn poll_event(&self, timeout: Duration) -> io::Result<Option<KeyEvent>> {
        if poll(timeout)? {
            match read()? {
                Event::Key(key_event) => Ok(Some(key_event)),
                Event::Resize(_, _) => Ok(None), // Handle resize in main loop
                _ => Ok(None),
            }
        } else {
            Ok(None)
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = execute!(stdout(), Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}