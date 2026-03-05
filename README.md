This repository provides Python bindings for the [Eclipse uProtocol Rust](https://github.com/eclipse-uprotocol/up-rust) library. Built using PyO3, it allows developers to seamlessly integrate high-performance, low-overhead uProtocol communication into their Python applications.

---

## Features

- 🚀 **High Performance**: Rust-powered implementations with minimal Python overhead
- 🔒 **Type Safe**: Full type hints and stub files for excellent IDE support
- 📡 **Complete uProtocol Support**: Publishers, Notifiers, and Transport implementations
- 🐍 **Pythonic API**: Easy-to-use interfaces that feel natural in Python
- ⚡ **Async Ready**: Built on Tokio async runtime for efficient I/O operations

## Installation (Comming Soon)

Install from PyPI:

```bash
# Basic installation (includes LocalTransport and core features)
pip install up-rust-py

# Build from source with specific transports:
pip install up-rust-py[zenoh]  # Note: Requires build tools (see below)
pip install up-rust-py[all]    # All features
```

**Important**: The PyPI wheel includes only the base features. For transport protocols like Zenoh, you need to either:

1. **Build from source** (recommended for transport features):
   ```bash
   pip install maturin
   pip install up-rust-py --no-binary up-rust-py --config-settings="--features=zenoh"
   ```

2. **Use a Docker image** with pre-built binaries (coming soon)

Or using uv:

```bash
uv add up-rust-py
# Build with features
uv pip install up-rust-py --no-binary up-rust-py
```

### Optional Dependencies

up-rust-py supports modular installation through build-time features:

| Feature | Description | Build Command |
|---------|-------------|---------------|
| `zenoh` | Zenoh network transport | `pip install --no-binary up-rust-py"` |

**Development Installation** (includes all features):

```bash
git clone https://github.com/eclipse-uprotocol/up-rust-py.git
cd up-rust-py
pip install maturin
maturin develop --features all-transports
```

## Quick Start

### Simple Publisher (Local Transport)

For in-process communication without network overhead:

```bash
python examples/simple_publish.py

python examples/simple_notify.py
```

## Components

### LocalTransport
In-process message transport for testing and local communication without network overhead. Best for single-process applications and testing.

### UPTransportZenoh
Zenoh-based network transport for distributed communication across network boundaries. Enables pub/sub patterns between different processes, devices, or vehicles. Requires `zenoh` extra.

### StaticUriProvider
Creates and manages uProtocol URIs for identifying entities in the network.

### SimplePublisher
High-level API for publishing messages to specific resources. Works with any transport (Local or Zenoh).

### SimpleNotifier
Send and receive notifications between uEntities with listener callbacks.

### UPayload
Message payload wrapper supporting strings and raw bytes with protobuf format.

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
uv run maturin develop

# Run tests
uv run pytest

# Run examples
uv run python examples/simple_publish.py
uv run python examples/simple_notify.py

# Run Zenoh examples (requires zenoh extra)
uv add up-rust-py --extra zenoh

# Terminal 1: Start subscriber
uv run python examples/simple_zenoh_subscriber.py

# Terminal 2: Start publisher
uv run python examples/simple_zenoh_publisher.py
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
