# Replay Inspector

A Rust library and CLI for analyzing local replay files. The current analyzer
reads completed Fortnite 43.10 replays and exports chest openings attributed to
the recorder, along with openings whose author could not be resolved. It runs
independently of Fortnite and FortMapp.

## Run

Requires Rust 1.89.0 or newer and a working Rust linker. Build and test on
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

## Reading the result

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
