# bat-c

[![test](https://github.com/kojix2/bat-c/actions/workflows/test.yml/badge.svg)](https://github.com/kojix2/bat-c/actions/workflows/test.yml)
[![Lines of Code](https://img.shields.io/endpoint?url=https%3A%2F%2Ftokei.kojix2.net%2Fbadge%2Fgithub%2Fkojix2%2Fbat-c%2Flines)](https://tokei.kojix2.net/github/kojix2/bat-c)

Provides a C API for [bat](https://github.com/sharkdp/bat) syntax highlighter, enabling its use from various programming languages via FFI.

![screenshot](screenshot.png)

## Installation

Download binaries from [GitHub Releases](https://github.com/kojix2/bat-c/releases).

From source code:

```sh
git clone https://github.com/kojix2/bat-c
cd bat-c
cargo build --release
# target/release/libbat_c.so (Linux), libbat_c.dylib (macOS), bat_c.dll (Windows)
```

On macOS, the dynamic library uses `@rpath`. Add its directory to your executable's run path when linking, or set `DYLD_LIBRARY_PATH` when running.

## API Reference

[`bat.h`](bat.h) defines the C API and documents input types, options, and ownership rules.
Both print functions return 0 on success and 1 on error. Free strings returned by
`bat_pretty_print_to_string` with `bat_free_string`.

See the [C example](examples/C/basic.c) for a complete call, including how to free the output.

## Multi-Language Examples

Examples demonstrating how to use bat-c from various programming languages via FFI:

- **[C](examples/C/)** - Direct usage with Makefile
- **[Python](examples/Python/)** - Using ctypes
- **[Go](examples/Go/)** - Using cgo with dynamic/static linking
- **[Ruby](examples/Ruby/)** - Using ffi gem
- **[Julia](examples/Julia/)** - Using ccall
- **[D](examples/D/)** - Using extern(C) with dmd/ldc2
- **[Zig](examples/Zig/)** - Using extern declarations with build.zig
- **[Nim](examples/Nim/)** - Using importc pragma
- **[V](examples/V/)** - Using V's C interop
- **[Odin](examples/Odin/)** - Using foreign import
- **[TypeScript/Node.js](examples/TypeScript/)** - Using Node-API (N-API)

Each example directory contains:
- `basic` - Simple example highlighting HTML code
- `self_print` - Example that syntax-highlights its own source file
- `README.md` - Build and run instructions specific to that language

All examples require building the Rust library first:
```sh
cargo build --release
```

## Wombat

[Wombat](https://github.com/kojix2/wombat) - [Crystal](https://github.com/crystal-lang/crystal) bindings

## Development

### Running Tests

To run tests written in Rust:

```sh
cargo test
```

To run the C tests on Linux or macOS:

```sh
cargo build
./test/test.sh
```

On Windows, run `test\test.bat` after `cargo build` from a Visual Studio Developer Command Prompt.

### Creating Header Files

```sh
cargo install cbindgen
cbindgen --config cbindgen.toml --output bat.h src/lib.rs
```

## License

MIT
