pub mod cli;
pub mod matrix;
pub mod neural;
pub mod terminal;

pub use cli::{Args, BoldMode, MatrixColor};
pub use matrix::MatrixRenderer;
pub use neural::WeightProvider;
pub use terminal::Terminal;