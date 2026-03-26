# Shell Shims

Lightweight Rust-based command-line wrappers for launching `sh` and `cygpath` on Windows.

## Installation

1. Ensure you have [Rust](https://rustup.rs/) installed
2. Clone this repository
3. Install both binaries to your Cargo bin directory:
   ```cmd
   just install
   ```
4. The executables will be installed to `~/.cargo/bin/` (which should be in your PATH)

## Configuration

The application paths are hardcoded to the default Windows locations:
- sh: `C:\Program Files\Git\bin\sh.exe`
- cygpath: `C:\Program Files\Git\usr\bin\cygpath.exe`

If your installations are in different locations, modify the constants in `sh/src/main.rs` and `cygpath/src/main.rs` before installing.

## License

MIT License - see [LICENSE](LICENSE) file for details.
