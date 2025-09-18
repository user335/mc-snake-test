use crossterm::event::{poll, read, Event, KeyCode, KeyEvent};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType};
use crossterm::{cursor, execute, queue, style};
use rand::Rng;
use std::collections::VecDeque;
use std::io::{stdout, Stdout, Write};
use std::time::{Duration, Instant};

const WIDTH: u16 = 40;
const HEIGHT: u16 = 20;
const TICK_RATE_MS: u64 = 100;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Point {
    x: u16,
    y: u16,
}

struct Game {
    snake: VecDeque<Point>,
    dir: Direction,
    apple: Point,
    stdout: Stdout,
    score: usize,
    game_over: bool,
}

impl Game {
    fn new() -> Game {
        let mut snake = VecDeque::new();
        snake.push_back(Point { x: WIDTH / 2, y: HEIGHT / 2 });
        snake.push_back(Point { x: WIDTH / 2 - 1, y: HEIGHT / 2 });

        let apple = Game::random_apple(&snake);

        Game {
            snake,
            dir: Direction::Right,
            apple,
            stdout: stdout(),
            score: 0,
            game_over: false,
        }
    }

    fn random_apple(snake: &VecDeque<Point>) -> Point {
        let mut rng = rand::thread_rng();
        loop {
            let x = rng.gen_range(1..=WIDTH - 2);
            let y = rng.gen_range(1..=HEIGHT - 2);
            let p = Point { x, y };
            if !snake.iter().any(|s| *s == p) {
                return p;
            }
        }
    }

    fn change_dir(&mut self, new_dir: Direction) {
        // Prevent reversing directly
        match (self.dir, new_dir) {
            (Direction::Up, Direction::Down) => {}
            (Direction::Down, Direction::Up) => {}
            (Direction::Left, Direction::Right) => {}
            (Direction::Right, Direction::Left) => {}
            _ => self.dir = new_dir,
        }
    }

    fn step(&mut self) {
        if self.game_over {
            return;
        }

        let head = *self.snake.front().expect("snake has at least one segment");
        let new_head = match self.dir {
            Direction::Up => Point { x: head.x, y: head.y.saturating_sub(1) },
            Direction::Down => Point { x: head.x, y: head.y.saturating_add(1) },
            Direction::Left => Point { x: head.x.saturating_sub(1), y: head.y },
            Direction::Right => Point { x: head.x.saturating_add(1), y: head.y },
        };

        // Check wall collisions
        if new_head.x == 0 || new_head.x >= WIDTH - 1 || new_head.y == 0 || new_head.y >= HEIGHT - 1 {
            self.game_over = true;
            return;
        }

        // Check self collisions
        if self.snake.iter().any(|s| *s == new_head) {
            self.game_over = true;
            return;
        }

        self.snake.push_front(new_head);

        // Check apple
        if new_head == self.apple {
            self.score += 1;
            self.apple = Game::random_apple(&self.snake);
        } else {
            self.snake.pop_back();
        }
    }

    fn draw(&mut self) -> crossterm::Result<()> {
        let out = &mut self.stdout;
        queue!(out, cursor::Hide)?;
        queue!(out, cursor::MoveTo(0, 0))?;
        queue!(out, Clear(ClearType::All))?;

        // Top border
        queue!(out, style::Print("+"))?;
        for _ in 0..WIDTH - 2 {
            queue!(out, style::Print("-"))?;
        }
        queue!(out, style::Print("+\n"))?;

        for y in 1..HEIGHT - 1 {
            queue!(out, style::Print("|"))?;
            for x in 1..WIDTH - 1 {
                let p = Point { x, y };
                if self.snake.front().map(|h| *h == p).unwrap_or(false) {
                    queue!(out, style::Print("@"))?; // head
                } else if self.snake.iter().any(|s| *s == p) {
                    queue!(out, style::Print("o"))?; // body
                } else if self.apple == p {
                    queue!(out, style::Print("*") )?; // apple
                } else {
                    queue!(out, style::Print(" "))?;
                }
            }
            queue!(out, style::Print("|\n"))?;
        }

        // Bottom border
        queue!(out, style::Print("+"))?;
        for _ in 0..WIDTH - 2 {
            queue!(out, style::Print("-"))?;
        }
        queue!(out, style::Print("+\n"))?;

        queue!(out, style::Print(format!("Score: {}\n", self.score)))?;

        if self.game_over {
            queue!(out, style::Print("Game Over! Press 'q' to quit or 'r' to restart\n"))?;
        }

        out.flush()?;
        Ok(())
    }

    fn run(&mut self) -> crossterm::Result<()> {
        enable_raw_mode()?;
        let mut last_tick = Instant::now();
        self.draw()?;

        loop {
            let timeout = Duration::from_millis(TICK_RATE_MS);
            if poll(timeout)? {
                if let Event::Key(KeyEvent { code, .. }) = read()? {
                    match code {
                        // Char keys (handle case-insensitively)
                        KeyCode::Char(c) => match c.to_ascii_lowercase() {
                            'q' => break,
                            'w' => self.change_dir(Direction::Up),
                            's' => self.change_dir(Direction::Down),
                            'a' => self.change_dir(Direction::Left),
                            'd' => self.change_dir(Direction::Right),
                            'r' => {
                                if self.game_over {
                                    *self = Game::new();
                                    self.draw()?;
                                }
                            }
                            _ => {}
                        },
                        // Arrow keys
                        KeyCode::Up => self.change_dir(Direction::Up),
                        KeyCode::Down => self.change_dir(Direction::Down),
                        KeyCode::Left => self.change_dir(Direction::Left),
                        KeyCode::Right => self.change_dir(Direction::Right),
                        // Escape to quit as alternative
                        KeyCode::Esc => break,
                        _ => {}
                    }
                }
            }

            if last_tick.elapsed() >= Duration::from_millis(TICK_RATE_MS) {
                last_tick = Instant::now();
                if !self.game_over {
                    self.step();
                }
                self.draw()?;
            }
        }

        disable_raw_mode()?;
        execute!(self.stdout, cursor::Show)?;
        Ok(())
    }
}

fn main() -> crossterm::Result<()> {
    let mut game = Game::new();
    game.run()
}
