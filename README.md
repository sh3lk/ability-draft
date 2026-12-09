# Ability Draft

![Ability Draft](img.png)

An ability draft for Deadlock

## Running


- `modlock dev --watch .` starts a local server with the mod, launches Deadlock and reloads the mod on each save.
- `modlock play --host .` starts a server for a friend and prints a code. The friend joins with `modlock join <code>`.

## Development

The mod is written in Rust, so building it needs [Rust](https://rustup.rs/) with the `wasm32-wasip1` target: `rustup target add wasm32-wasip1`.

The code is in `src/`: `flow.rs` holds the mod and hands each event to its stage, `stage/` has the stages, each with its own data, `person.rs` has what the mod remembers of one connection, and `draft/`, `lobby/`, `match/`, `broker/` and `ui/` handle their own parts. `cargo test --target x86_64-pc-windows-msvc` runs the draft's tests.

After a Deadlock update, regenerate the hero table. The script finds the game in Steam's libraries; `--modlock` names the Modlock command line, and may be left out when `modlock` is on the PATH:

```bash
python tools/update_heroes.py --modlock path/to/modlock-windows-amd64.exe
```
