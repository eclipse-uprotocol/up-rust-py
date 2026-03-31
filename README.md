This repository provides Python bindings for the [Eclipse uProtocol Rust](https://github.com/eclipse-uprotocol/up-rust) library. Built using PyO3, it allows developers to seamlessly integrate high-performance, low-overhead uProtocol communication into their Python applications.

---

## Features

- 🚀 **High Performance**: Rust-powered implementations with minimal Python overhead
- 🔒 **Type Safe**: Full type hints and stub files for excellent IDE support
- 📡 **Complete uProtocol Support**: Publishers, Notifiers, and Transport implementations
- 🐍 **Pythonic API**: Easy-to-use interfaces that feel natural in Python
- ⚡ **Async Ready**: Built on Tokio async runtime for efficient I/O operations

**Important**: The PyPI wheel includes only the base features. For transport protocols like Zenoh, you need to either:

1. **Build from source using virtualenv**:

```bash
# create virtualenv
virtualenv up-rust-py
# activate virtualenv
source up-rust-py/bin/activate
# install required dep to build
pip install maturin
git clone https://github.com/eclipse-uprotocol/up-rust-py.git
maturin build --features zenoh
# To build with zenoh
maturin build --features zenoh
```

2. **Build from source using uv**

```bash
git clone https://github.com/eclipse-uprotocol/up-rust-py.git
uv sync
uv run maturin build
# To build with zenoh
uv run maturin build --features zenoh
```

## Quick Start

### Simple Publisher (Local Transport)

For in-process communication without network overhead:

```bash
uv run examples/simple_publish.py

uv run examples/simple_notify.py
```

## Zenoh Publisher and Subscriber

For zenoh communication

```bash
uv run examples/simple_zenoh_publisher.py

uv run examples/simple_zenoh_subscriber.py
```

## Development

### Building from Source

Requirements:
- Python 3.10+
- Rust toolchain (for building)
- uv or virtualenv (optional but recommended)

```bash
# Clone the repository
git clone https://github.com/eclipse-uprotocol/up-rust-py.git
cd up-rust-py

# Build in development mode
uv run maturin develop --features all

# Run tests
uv run pytest
```

### Building Wheels

```bash
# Build release wheel
uv run maturin build --release

# Build and publish to PyPI
uv run maturin publish
```

## Architecture

up-rust-py bridges Python and Rust using [PyO3](https://pyo3.rs/):

- **Rust Core**: High-performance implementations from [up-rust](https://github.com/eclipse-uprotocol/up-rust)
- **PyO3 Bindings**: Zero-cost abstractions between Python and Rust
- **Python API**: Pythonic interfaces with full type hints

Each async operation maintains its own Tokio runtime for thread-safe execution across the Python/Rust boundary.

## Links

- [Eclipse uProtocol Specification](https://github.com/eclipse-uprotocol/up-spec)
- [up-rust (Rust Implementation)](https://github.com/eclipse-uprotocol/up-rust)
- [PyO3 Documentation](https://pyo3.rs/)
- [Issue Tracker](https://github.com/eclipse-uprotocol/up-rust-py/issues)

## Acknowledgments

Built with:
- [Eclipse uProtocol](https://github.com/eclipse-uprotocol) - The underlying protocol specification
- [PyO3](https://pyo3.rs/) - Rust bindings for Python
- [Maturin](https://www.maturin.rs/) - Build tool for Rust/Python projects
