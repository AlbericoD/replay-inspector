# Replay Inspector desktop

A local, read-only GPUI viewer for Fortnite chest openings and Heroes of the
Storm match summaries. Choose **Open replay…** or press **Ctrl+O**. Canceling
the picker keeps the current screen. The app calls the library on a background
executor and displays only the public report fields.

![Synthetic Heroes of the Storm report grouped by team](summary.png)

## Run on Windows x64

Install rustup and Visual Studio Build Tools with **Desktop development with C++**,
the x64 MSVC tools, and a Windows 10 or 11 SDK. Use a Developer PowerShell
with the x64 tools available. From the repository root:

```powershell
rustup toolchain install 1.95.0-x86_64-pc-windows-msvc --profile minimal
cd desktop
cargo +1.95.0-x86_64-pc-windows-msvc test --locked
cargo +1.95.0-x86_64-pc-windows-msvc run --locked
```

GPUI uses Direct3D on Windows. Release builds also need the SDK's `fxc.exe`;
if GPUI cannot locate it, set `GPUI_FXC_PATH` to the executable's full path.

For a sample match, pick `tests/fixtures/summary.StormReplay`. To create a
Fortnite sample, run the following from the **repository root**, then open the
result in the app:

```sh
cargo +1.89.0 run --locked --example synthetic_replay -- synthetic-demo.replay
```

The desktop crate has its own manifest, lockfile and pinned Rust 1.95.0
toolchain. The parent library and CLI continue to build independently on Rust
1.89.0. On Linux the viewer uses X11, Vulkan, fontconfig, xkbcommon/X11 and a
desktop portal with a file chooser. In a configured desktop session, run
`cd desktop` and `cargo run --locked`.

The match duration displays whole minutes and seconds of game time. Team labels
use the recorded team ID. Fortnite positions are XYZ in Unreal centimeters.
When only the opener's position was observed, the row labels it **Opener**.
