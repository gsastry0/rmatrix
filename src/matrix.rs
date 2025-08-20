use crate::cli::{Args, BoldMode, MatrixColor};
use crate::neural::WeightProvider;
use crate::terminal::Terminal;
use crossterm::event::KeyCode;
use rand::{thread_rng, Rng};
use std::io;
use std::time::{Duration, Instant};

#[derive(Clone)]
struct MatrixCell {
    val: i32,
    is_head: bool,
}

impl MatrixCell {
    fn new() -> Self {
        Self {
            val: -1,
            is_head: false,
        }
    }
}

pub struct MatrixRenderer {
    terminal: Terminal,
    matrix: Vec<Vec<MatrixCell>>,
    lengths: Vec<usize>,
    spaces: Vec<usize>,
    updates: Vec<usize>,
    
    // Configuration
    screensaver: bool,
    asynch: bool,
    bold_mode: BoldMode,
    oldstyle: bool,
    classic: bool,
    changes: bool,
    rainbow: bool,
    lambda: bool,
    lock: bool,
    color: MatrixColor,
    update_delay: u8,
    message: Option<String>,
    
    // Character generation
    weight_provider: Option<WeightProvider>,
    randmin: i32,
    randmax: i32,
    
    // State
    count: usize,
    paused: bool,
}

impl MatrixRenderer {
    pub fn new(args: Args) -> io::Result<Self> {
        let terminal = Terminal::new()?;
        let width = terminal.width() as usize;
        let height = terminal.height() as usize;
        
        // Initialize matrix
        let mut matrix = vec![vec![MatrixCell::new(); width]; height + 1];
        
        // Initialize arrays
        let mut lengths = vec![0; width];
        let mut spaces = vec![0; width];
        let mut updates = vec![0; width];
        
        let mut rng = thread_rng();
        
        // Set up character ranges
        let (randmin, randmax) = if args.classic {
            // Half-width kana characters
            (0xff66, 0xff9d)
        } else if args.linux || args.xwindow {
            (166, 217)
        } else {
            (33, 123)
        };
        
        // Initialize columns
        for j in (0..width).step_by(2) {
            spaces[j] = rng.gen_range(1..=height);
            lengths[j] = rng.gen_range(3..=(height.saturating_sub(3)));
            matrix[1][j].val = ' ' as i32;
            updates[j] = rng.gen_range(1..=3);
        }
        
        // Load weights if specified
        let weight_provider = if let Some(weights_path) = &args.weights {
            Some(WeightProvider::from_file(weights_path)?)
        } else {
            None
        };
        
        let mut renderer = Self {
            terminal,
            matrix,
            lengths,
            spaces,
            updates,
            screensaver: args.screensaver,
            asynch: args.asynch,
            bold_mode: args.get_bold_mode(),
            oldstyle: args.oldstyle,
            classic: args.classic,
            changes: args.changes,
            rainbow: args.rainbow,
            lambda: args.lambda,
            lock: args.lock,
            color: args.get_color(),
            update_delay: args.update,
            message: args.message.or_else(|| {
                if args.lock {
                    Some("Computer locked.".to_string())
                } else {
                    None
                }
            }),
            weight_provider,
            randmin,
            randmax,
            count: 0,
            paused: false,
        };
        
        renderer.init_matrix()?;
        Ok(renderer)
    }
    
    fn init_matrix(&mut self) -> io::Result<()> {
        let width = self.terminal.width() as usize;
        let height = self.terminal.height() as usize;
        
        // Reinitialize matrix if size changed
        self.matrix = vec![vec![MatrixCell::new(); width]; height + 1];
        self.lengths.resize(width, 0);
        self.spaces.resize(width, 0);
        self.updates.resize(width, 0);
        
        let mut rng = thread_rng();
        
        // Initialize matrix values
        for i in 0..=height {
            for j in (0..width).step_by(2) {
                self.matrix[i][j].val = -1;
            }
        }
        
        for j in (0..width).step_by(2) {
            self.spaces[j] = rng.gen_range(1..=height);
            self.lengths[j] = rng.gen_range(3..=(height.saturating_sub(3)));
            self.matrix[1][j].val = ' ' as i32;
            self.updates[j] = rng.gen_range(1..=3);
        }
        
        Ok(())
    }
    
    fn get_random_char(&mut self) -> i32 {
        if let Some(ref mut provider) = self.weight_provider {
            provider.next_char() as i32
        } else {
            let mut rng = thread_rng();
            rng.gen_range(self.randmin..=self.randmax)
        }
    }
    
    fn update_matrix(&mut self) -> io::Result<()> {
        let width = self.terminal.width() as usize;
        let height = self.terminal.height() as usize;
        
        self.count += 1;
        if self.count > 4 {
            self.count = 1;
        }
        
        let mut rng = thread_rng();
        
        for j in (0..width).step_by(2) {
            if (self.count > self.updates[j] || !self.asynch) && !self.paused {
                
                if self.oldstyle {
                    // Old style scrolling
                    for i in (1..height).rev() {
                        self.matrix[i][j].val = self.matrix[i - 1][j].val;
                    }
                    
                    let random = rng.gen_range(self.randmin..=(self.randmax + 8));
                    
                    if self.matrix[1][j].val == 0 {
                        self.matrix[0][j].val = 1;
                    } else if self.matrix[1][j].val == ' ' as i32 || self.matrix[1][j].val == -1 {
                        if self.spaces[j] > 0 {
                            self.matrix[0][j].val = ' ' as i32;
                            self.spaces[j] -= 1;
                        } else {
                            if rng.gen_range(0..3) == 1 {
                                self.matrix[0][j].val = 0;
                            } else {
                                self.matrix[0][j].val = self.get_random_char();
                            }
                            self.spaces[j] = rng.gen_range(1..=height);
                        }
                    } else if random > self.randmax && self.matrix[1][j].val != 1 {
                        self.matrix[0][j].val = ' ' as i32;
                    } else {
                        self.matrix[0][j].val = self.get_random_char();
                    }
                } else {
                    // New style scrolling (default)
                    if self.matrix[0][j].val == -1 && self.matrix[1][j].val == ' ' as i32 && self.spaces[j] > 0 {
                        self.spaces[j] -= 1;
                    } else if self.matrix[0][j].val == -1 && self.matrix[1][j].val == ' ' as i32 {
                        self.lengths[j] = rng.gen_range(3..=(height.saturating_sub(3)));
                        self.matrix[0][j].val = self.get_random_char();
                        self.spaces[j] = rng.gen_range(1..=height);
                    }
                    
                    let mut i = 0;
                    let mut first_col_done = false;
                    
                    while i <= height {
                        // Skip over spaces
                        while i <= height && (self.matrix[i][j].val == ' ' as i32 || self.matrix[i][j].val == -1) {
                            i += 1;
                        }
                        
                        if i > height {
                            break;
                        }
                        
                        // Go to the head of this column
                        let z = i;
                        let mut y = 0;
                        
                        while i <= height && (self.matrix[i][j].val != ' ' as i32 && self.matrix[i][j].val != -1) {
                            self.matrix[i][j].is_head = false;
                            if self.changes && rng.gen_range(0..8) == 0 {
                                self.matrix[i][j].val = self.get_random_char();
                            }
                            i += 1;
                            y += 1;
                        }
                        
                        if i > height {
                            self.matrix[z][j].val = ' ' as i32;
                            continue;
                        }
                        
                        self.matrix[i][j].val = self.get_random_char();
                        self.matrix[i][j].is_head = true;
                        
                        if y > self.lengths[j] || first_col_done {
                            self.matrix[z][j].val = ' ' as i32;
                            self.matrix[0][j].val = -1;
                        }
                        first_col_done = true;
                        i += 1;
                    }
                }
            }
        }
        
        Ok(())
    }
    
    fn render(&mut self) -> io::Result<()> {
        let width = self.terminal.width() as usize;
        let height = self.terminal.height() as usize;
        
        let (y_start, y_end) = if self.oldstyle {
            (0, height - 1)
        } else {
            (1, height)
        };
        
        let mut rng = thread_rng();
        
        for i in y_start..=y_end {
            for j in (0..width).step_by(2) {
                let cell = &self.matrix[i][j];
                let display_y = if self.oldstyle { i } else { i - 1 };
                
                if display_y >= height {
                    continue;
                }
                
                let ch = if cell.val == 0 {
                    if self.classic || self.terminal.width() > 0 { // xwindow check simplified
                        '●' // bullet character
                    } else {
                        '&'
                    }
                } else if cell.val == -1 {
                    ' '
                } else if cell.val == 1 {
                    '|'
                } else if self.lambda && cell.val != ' ' as i32 {
                    'λ'
                } else {
                    char::from_u32(cell.val as u32).unwrap_or(' ')
                };
                
                let color = if self.rainbow {
                    match rng.gen_range(0..6) {
                        0 => MatrixColor::Green,
                        1 => MatrixColor::Blue,
                        2 => MatrixColor::Yellow,
                        3 => MatrixColor::Cyan,
                        4 => MatrixColor::Magenta,
                        5 => MatrixColor::Red,
                        _ => MatrixColor::Green,
                    }
                } else if cell.val == 0 || (cell.is_head && !self.rainbow) {
                    MatrixColor::White
                } else {
                    self.color
                };
                
                let is_bold = match self.bold_mode {
                    BoldMode::All => true,
                    BoldMode::Some => cell.val == 0 || cell.is_head || (cell.val % 2 == 0),
                    BoldMode::None => false,
                };
                
                self.terminal.draw_char(j as u16, display_y as u16, ch, color, is_bold)?;
            }
        }
        
        // Draw message if present
        if let Some(ref message) = self.message {
            self.terminal.draw_message(message)?;
        }
        
        self.terminal.flush()?;
        Ok(())
    }
    
    pub fn run(&mut self) -> io::Result<()> {
        self.terminal.clear()?;
        
        let mut last_update = Instant::now();
        
        loop {
            // Check for terminal resize
            if self.terminal.check_resize()? {
                self.init_matrix()?;
                self.terminal.clear()?;
            }
            
            // Handle input
            let timeout = Duration::from_millis((self.update_delay as u64) * 10);
            if let Some(key_event) = self.terminal.poll_event(timeout)? {
                match key_event.code {
                    KeyCode::Char('q') => {
                        if !self.lock {
                            break;
                        }
                    }
                    KeyCode::Char('a') => {
                        self.asynch = !self.asynch;
                    }
                    KeyCode::Char('b') => {
                        self.bold_mode = BoldMode::Some;
                    }
                    KeyCode::Char('B') => {
                        self.bold_mode = BoldMode::All;
                    }
                    KeyCode::Char('n') => {
                        self.bold_mode = BoldMode::None;
                    }
                    KeyCode::Char('L') => {
                        self.lock = true;
                    }
                    KeyCode::Char('r') => {
                        self.rainbow = !self.rainbow;
                    }
                    KeyCode::Char('m') => {
                        self.lambda = !self.lambda;
                    }
                    KeyCode::Char('p') | KeyCode::Char('P') => {
                        self.paused = !self.paused;
                    }
                    KeyCode::Char(c) if c.is_ascii_digit() => {
                        self.update_delay = c.to_digit(10).unwrap() as u8;
                    }
                    KeyCode::Char('!') => {
                        self.color = MatrixColor::Red;
                        self.rainbow = false;
                    }
                    KeyCode::Char('@') => {
                        self.color = MatrixColor::Green;
                        self.rainbow = false;
                    }
                    KeyCode::Char('#') => {
                        self.color = MatrixColor::Yellow;
                        self.rainbow = false;
                    }
                    KeyCode::Char('$') => {
                        self.color = MatrixColor::Blue;
                        self.rainbow = false;
                    }
                    KeyCode::Char('%') => {
                        self.color = MatrixColor::Magenta;
                        self.rainbow = false;
                    }
                    KeyCode::Char('^') => {
                        self.color = MatrixColor::Cyan;
                        self.rainbow = false;
                    }
                    KeyCode::Char('&') => {
                        self.color = MatrixColor::White;
                        self.rainbow = false;
                    }
                    _ => {
                        if self.screensaver {
                            break;
                        }
                    }
                }
            }
            
            // Update and render
            let now = Instant::now();
            if now.duration_since(last_update) >= timeout {
                self.update_matrix()?;
                self.render()?;
                last_update = now;
            }
        }
        
        Ok(())
    }
}