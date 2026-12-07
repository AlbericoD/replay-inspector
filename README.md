# Replay Inspector

A Rust library and CLI for analyzing local replay files. It summarizes Heroes of the Storm matches. For
completed Fortnite 43.10 replays, it exports chest openings attributed to the
recorder, along with openings whose author could not be resolved. It runs
independently of Fortnite and FortMapp.

The [desktop app](desktop/README.md) opens either format in a local file picker.

## Run

Requires Rust 1.89.0 or newer, a working linker and a C compiler for libbzip2. Build and test on
Ubuntu 24.04 x86-64 with:

```sh
cargo build --locked
cargo test --locked
cargo run --release --locked -- "/path/to/match.replay"
```

To try it without a game replay:

```sh
cargo run --locked --example synthetic_replay -- ./synthetic-demo.replay
cargo run --locked -- ./synthetic-demo.replay
```

The example includes an opening by the recorder, an opening by another
player, a chest left closed, a destroyed chest and an opening with no recorded
searcher. Expected output:

```json
{
  "schemaVersion": 1,
  "coordinateSpace": "unreal-cm",
  "local": [
    {
      "timeMs": 2000.0,
      "position": { "x": 100.0, "y": 200.0, "z": 300.0 }
    }
  ],
  "unknown": [
    {
      "timeMs": 5000.0,
      "position": { "x": 1000.0, "y": 1100.0, "z": 1200.0 },
      "reason": "missing_searching_pawn"
    }
  ]
}
```

## Heroes of the Storm

Run `replay-inspector match.StormReplay` (case-insensitive extension), or call
`analyze_game(Game::HeroesOfTheStorm, reader)` with a local seekable reader.
The offline reader opens the MPQ header and the optional `replay.details`
member. The header signature must identify Heroes of the Storm and its base
build must have an exact embedded protocol. Archives are limited to 128 MiB.

The summary contains the map title, client `build`, protocol `baseBuild`,
and `durationSeconds` of game time (16 game loops per second). Each
non-observer entry reports its hero, recorded team ID and `won` result.
Unavailable scalar fields and undecided results are JSON null. Missing match
details give a null map and an empty hero list. Names, account IDs, chat and
raw sections are excluded. Try the entirely synthetic match with:

```sh
cargo run --locked -- tests/fixtures/summary.StormReplay
```

Other filenames retain the Fortnite CLI behavior. Library callers can keep
using `analyze_replay(reader)` for the original typed Fortnite report.

## Reading the Fortnite result

- `timeMs` comes from the replay frame. `position` is the chest position in
  Unreal centimeters when its transform is available. For a local opening
  with `position: null`, `openerPosition` may contain a separate recent
  position of the confirmed opener, sampled within the preceding second.
- Attribution uses a replicated opening transition and the same chest's
  `SearchingPawn`, then resolves the pawn's player state to the replay
  recorder. Conflicting references, missing mappings and missing recorder
  information yield an entry in `unknown`. A confirmed opening by another
  player is omitted. Player position is never used to attribute an opening.
- The reader supports selected chest classes and the network stream of
  completed 43.10 recordings. The report only reflects transitions observed
  in those streams. An empty report means no matching observations were decoded.
- Invalid, incomplete and unsupported inputs produce an error on stderr and a
  nonzero exit status. The parser does not emit raw replay data, player names
  or player IDs.

Call `replay_inspector::analyze_replay(input)` with a `Read + Seek`
source to obtain the same typed report from Rust.

## License

MIT. The [FortniteReplayDecompressor documentation and MIT-licensed reader
sources](https://github.com/Shiqan/FortniteReplayDecompressor/tree/76f74c1f640069afdba71b6468e2f819327893c2)
were references for the replay wire format. FortMapp's existing reader served
as a behavior reference. Dependency versions and license expressions are
listed in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
