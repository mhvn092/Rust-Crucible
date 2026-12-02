//! Exercise 04: Structs, Enums (ADTs), Pattern Matching & `let-else`

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Echo(String),
    Batch(Vec<Command>),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Bot {
    pub x: i32,
    pub y: i32,
    pub logs: Vec<String>,
    pub halted: bool,
}

impl Bot {
    pub fn new() -> Self {
        Self::default()
    }

    /// Execute `cmd` on `self`.
    /// - Ignore any commands if `self.halted` is already true!
    /// - `Quit` sets `halted = true`.
    /// - `Move { x, y }` translates `self.x += x`, `self.y += y`.
    /// - `Echo(msg)` pushes `msg` to `self.logs`.
    /// - `Batch(cmds)` executes each command in order (stopping immediately if `Quit` occurs).
    pub fn apply(&mut self, cmd: Command) {
        // TODO: exhaustively match Command
        let _ = cmd;
        todo!()
    }
}

/// Extract the first positive `Move` distance `|x| + |y|` from `cmds` using `let ... else` / `match` guards.
pub fn first_nonzero_move_manhattan(cmds: &[Command]) -> Option<i32> {
    // TODO: find first Command::Move { x, y } where x != 0 || y != 0
    todo!()
}
