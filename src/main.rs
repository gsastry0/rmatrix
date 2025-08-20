mod cli;
mod matrix;
mod neural;
mod terminal;

use clap::Parser;
use cli::Args;
use matrix::MatrixRenderer;
use std::io;

fn main() -> io::Result<()> {
    let args = Args::parse();
    
    let mut renderer = MatrixRenderer::new(args)?;
    renderer.run()
}
