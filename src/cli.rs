use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "rmatrix")]
#[command(about = "A Rust port of cmatrix with neural network weight visualization")]
#[command(version = "0.1.0")]
pub struct Args {
    /// Asynchronous scroll
    #[arg(short = 'a', long)]
    pub asynch: bool,

    /// Bold characters on
    #[arg(short = 'b', long)]
    pub bold: bool,

    /// All bold characters (overrides -b)
    #[arg(short = 'B', long)]
    pub all_bold: bool,

    /// Use Japanese characters as seen in the original matrix
    #[arg(short = 'c', long)]
    pub classic: bool,

    /// Force the linux $TERM type to be on
    #[arg(short = 'f', long)]
    pub force: bool,

    /// Linux mode (uses matrix console font)
    #[arg(short = 'l', long)]
    pub linux: bool,

    /// Lock mode (can be closed from another terminal)
    #[arg(short = 'L', long)]
    pub lock: bool,

    /// Use old-style scrolling
    #[arg(short = 'o', long)]
    pub oldstyle: bool,

    /// No bold characters (overrides -b and -B, default)
    #[arg(short = 'n', long)]
    pub no_bold: bool,

    /// "Screensaver" mode, exits on first keystroke
    #[arg(short = 's', long)]
    pub screensaver: bool,

    /// X window mode, use if your xterm is using mtx.pcf
    #[arg(short = 'x', long)]
    pub xwindow: bool,

    /// Characters change while scrolling
    #[arg(short = 'k', long)]
    pub changes: bool,

    /// Rainbow mode
    #[arg(short = 'r', long)]
    pub rainbow: bool,

    /// Lambda mode
    #[arg(short = 'm', long)]
    pub lambda: bool,

    /// Screen update delay (0-10, default 4)
    #[arg(short = 'u', long, default_value = "4")]
    pub update: u8,

    /// Use this color for matrix (default green)
    #[arg(short = 'C', long, default_value = "green")]
    pub color: String,

    /// Message to display in center of screen
    #[arg(short = 'M', long)]
    pub message: Option<String>,

    /// Use neural network weights from file or model name
    #[arg(short = 'w', long)]
    pub weights: Option<PathBuf>,
}

impl Args {
    pub fn get_bold_mode(&self) -> BoldMode {
        if self.no_bold {
            BoldMode::None
        } else if self.all_bold {
            BoldMode::All
        } else if self.bold {
            BoldMode::Some
        } else {
            BoldMode::None
        }
    }

    pub fn get_color(&self) -> MatrixColor {
        match self.color.to_lowercase().as_str() {
            "green" => MatrixColor::Green,
            "red" => MatrixColor::Red,
            "blue" => MatrixColor::Blue,
            "white" => MatrixColor::White,
            "yellow" => MatrixColor::Yellow,
            "cyan" => MatrixColor::Cyan,
            "magenta" => MatrixColor::Magenta,
            "black" => MatrixColor::Black,
            _ => MatrixColor::Green,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum BoldMode {
    None,
    Some,
    All,
}

#[derive(Debug, Clone, Copy)]
pub enum MatrixColor {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
}