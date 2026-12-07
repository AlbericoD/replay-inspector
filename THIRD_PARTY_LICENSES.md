# Dependency licenses

Versions are from `Cargo.lock`. The license expressions were checked against
Cargo package metadata and the license files in each downloaded crate.

| License expression | Crates |
|---|---|
| MIT OR Apache-2.0 | aes 0.9.4, block-padding 0.4.2, cipher 0.5.2, cpubits 0.1.1, cpufeatures 0.3.1, crypto-common 0.2.2, ecb 0.2.1, hybrid-array 0.4.15, inout 0.2.6, itoa 1.0.19, libc 0.2.191, lztans 0.1.1, proc-macro2 1.0.107, quote 1.0.47, serde 1.0.229, serde_core 1.0.229, serde_derive 1.0.229, serde_json 1.0.156, syn 3.0.10, typenum 1.20.1 |
| Unlicense OR MIT | memchr 2.8.4 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | unicode-ident 1.0.27 |
| MIT | zmij 1.0.23 |

Crates are resolved from crates.io and retain their own copyright and license
notices. This repository distributes the project's own source.

## Heroes of the Storm dependencies

| License expression | Additional packages in Cargo.lock |
|---|---|
| MIT | hots-replay-parser 0.1.8, simd-adler32 0.3.10 |
| MIT OR Apache-2.0 | bzip2 0.4.4, bzip2-sys 0.1.13+1.0.8, cc 1.13.0, cfg-if 1.0.5, crc32fast 1.5.6, equivalent 1.0.3, find-msvc-tools 0.1.17, flate2 1.1.11, hashbrown 0.17.2, indexmap 2.14.2, pkg-config 0.3.34, shlex 2.0.1 |
| 0BSD OR MIT OR Apache-2.0 | adler2 2.0.1 |
| MIT OR Zlib OR Apache-2.0 | miniz_oxide 0.9.1 |
| Zlib | foldhash 0.2.0, zlib-rs 0.6.9 |

The decoder declares Rust 1.88 and is MIT licensed, copyright 2026 symbiote-gg.
Its published THIRD_PARTY_LICENSES includes Blizzard Entertainment's 2015–2021
MIT notice for heroprotocol schemas and decoders, and Aku Kotkavuo's 2010–2014
BSD-2-Clause notice for mpyq. The bzip2-sys package also includes libbzip2
1.0.8 under the permissive bzip2-1.0.6 license, copyright 1996–2019 Julian
R Seward. Retain the applicable dependency notices when redistributing binaries.
