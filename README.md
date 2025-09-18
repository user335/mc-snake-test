# Snake Terminal (Rust)

A simple terminal-based Snake game written in Rust using `crossterm` for cross-platform terminal handling and `rand` for apple placement.

## Features
- Classic Snake gameplay with collision detection
- Terminal-based UI with bordered arena
- Score tracking
- Game over and restart functionality
- Cross-platform (Windows, macOS, Linux)

## Controls
- **Movement**: W/A/S/D or Arrow Keys (case-insensitive)
- **Quit**: Q or Escape
- **Restart**: R (after game over)

## Requirements
- Rust toolchain (rustc and cargo)
  - Install from https://rustup.rs if not present
  - On Windows: Download and run rustup-init.exe

## Build & Run

```powershell
# Clone or download this project, then from project root:
cargo run --release
```

For development builds:
```powershell
cargo run
```

## Game Elements
- `@` - Snake head
- `o` - Snake body segments  
- `*` - Apple (food)
- Border walls

## Git Workflow
This project includes a `.gitignore` file with Rust best practices:
```powershell
git init
git add .
git commit -m "Initial Snake game implementation"
```

## Project Structure
```
├── Cargo.toml          # Dependencies and project config
├── src/
│   └── main.rs        # Complete game implementation  
├── .gitignore         # Rust project gitignore
└── README.md          # This file
```

## Next Steps
- Add levels with increasing speed
- Implement high score persistence
- Add sound effects (with feature flags)
- Create standalone executable packaging
