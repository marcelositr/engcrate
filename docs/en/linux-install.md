# Linux installation

Engcrate 1.0.0 is currently a private, unreleased Linux candidate on main. The repository is private; access to it is required. No release tag or public binary/package has been published.

## Requirements

- Linux.
- Rust 1.89 or newer (the declared MSRV of the 1.0.0 candidate).
- A working C compiler and system linker. The bundled SQLite build compiles native C code; a system SQLite installation is not required.
- Git, when installing directly from the private repository.

Install the Rust toolchain through the official rustup distribution and ensure `cargo`, `rustc`, a C compiler and a linker are available in your shell.

## Install from the private Git repository

Configure Git authentication for the private repository first. Cargo uses Git to fetch the source, so the credentials must work with your normal Git command-line client.

```sh
cargo install --git https://github.com/marcelositr/engcrate.git --branch main --locked
```

Cargo installs the `engcrate` executable into its configured binary directory, normally `~/.cargo/bin`. Ensure that directory is in your `PATH`. This method installs the executable only; it does not install the system manual pages.

Check the installation:

```sh
engcrate version
engcrate --help
```

## Install the executable and manual pages

From a source checkout of main, run:

```sh
make build
sudo make install
```

This builds the Release executable and installs it under `/usr/local/bin`, with section 1 manual pages under `/usr/local/share/man/man1`. Override `PREFIX`, `BINDIR`, `MANDIR` or `DESTDIR` for packaging and staged installs. See the [Unix manual pages guide](man-pages.md).

## Install from an existing checkout

From the repository root on the branch or tag you intend to install. The current private beta is integrated into `main`:

```sh
make install
```

This installs the executable and manual pages using the Makefile. To install only the executable with Cargo, use `cargo install --path . --locked`.

## Build and run the local release binary

From the repository root:

```sh
cargo build --release --locked
./target/release/engcrate version
./target/release/engcrate --help
```

The release executable is `target/release/engcrate`. This method does not install or copy the binary elsewhere.

## First instance

Create an instance in a dedicated directory:

```sh
engcrate init ~/Engcrate
cd ~/Engcrate
engcrate doctor
engcrate today
```

The instance is user content. Keep it separate from the Engcrate product checkout and do not place personal notes, credentials or real project data in the product repository.

See the [first-use guide](first-use.md) for the complete capture, project, decision, search and MCP walkthrough.

## Updating

This beta has no supported automatic upgrade or data-migration command. Do not assume that replacing the executable performs a content migration. Back up the instance through the user's normal Git workflow before changing versions, and follow release-specific instructions.

## Platform scope

This beta is Linux-only. Windows and macOS are not currently offered or validated. The codebase must remain portable, but that engineering constraint is not a support claim.
