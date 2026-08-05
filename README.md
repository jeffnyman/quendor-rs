# Quendor

_A Specification-Accurate Z-Machine Implementation_

Quendor is a Z-Machine interpreter written in Rust, targeting story file
versions 1 through 8. That covers the Infocom-era formats (v1-v6) and the
later extensions that Inform emits (v7 and v8).

## Building

```sh
cargo build
cargo build --release

cargo run
cargo run --release
```

## Development

Commit messages follow the
[Conventional Commits](https://www.conventionalcommits.org/) specification,
enforced locally by [cocogitto](https://github.com/cocogitto/cocogitto).
The hook definitions live in `cog.toml`, but Git hooks themselves never
travel with a clone, so activating enforcement is a one-time step per
machine:

```sh
cargo install cocogitto
cog install-hook --all
```

After that, any commit whose message does not parse as a conventional
commit is rejected at commit time. To check a message without
committing:

```sh
cog verify "feat: add object table parsing"
```

## Reference Material

An `entharion` submodule holds the specifications and story files this
project is developed against. These are not required as part of building
and deploying Quendor, but they help during development.

If you want this reference material and if this is your first time checking
out the repo, run this command:

```sh
git submodule update --init --recursive
```

## Building the Reference Tools

Entharion includes three buildable C tools, each a nested submodule:

- `frotz` — the reference Z-Machine interpreter; its "dumb" build
  (`dfrotz`) runs in a plain terminal with no display dependencies.
- `ztools` — inspection utilities such as `infodump` (header, objects,
  dictionary) and `txd` (disassembler).
- `reform6` — an Inform 6 based compiler for producing story files.

Building them is optional. They are useful for comparing Quendor's
behavior against known-good implementations. All three need only a C
compiler, `make`, and a Unix-like environment.

### Prerequisites

**Windows.** The tools assume a Unix environment, so use WSL. From an
elevated PowerShell (rebooting if prompted, then creating a Unix user
when the Ubuntu shell first opens):

```powershell
wsl --install
```

Then, inside the Ubuntu shell, install the toolchain:

```sh
sudo apt update
sudo apt install build-essential groff
```

(`groff` is only needed to format the ztools man pages.)

Your Windows drives are visible in WSL under `/mnt`, so a checkout at
`F:\Projects\quendor-rs` is reachable at `/mnt/f/Projects/quendor-rs`.

**macOS.** Install the command line developer tools:

```sh
xcode-select --install
```

**Linux.** Install a compiler toolchain, e.g. on Debian/Ubuntu:

```sh
sudo apt update
sudo apt install build-essential groff
```

### Compiling

From the repository root (in WSL, macOS Terminal, or a Linux shell):

```sh
make -C entharion/ztools
make -C entharion/reform6
make -C entharion/frotz dumb
```

The binaries land in each tool's own directory, and each of those
repositories already ignores its build artifacts, so nothing shows up
as untracked in Git.

### Running

From a Unix shell:

```sh
./entharion/frotz/dfrotz entharion/zcode-infocom/ballyhoo-r97-s851218.z3
./entharion/ztools/infodump -i entharion/zcode-infocom/amfv-r77-s850814.z4
```

On Windows the binaries are Linux executables, but they can be invoked
directly from PowerShell by prefixing `wsl`:

```powershell
wsl ./entharion/frotz/dfrotz entharion/zcode-infocom/ballyhoo-r97-s851218.z3
```
