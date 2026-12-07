# Desktop dependency notices

GPUI 0.2.2 and the GPUI support crates are published under Apache-2.0 by
the Zed project. The application uses the registry releases. The standalone
desktop lockfile records the versions and checksums. See the [GPUI source
and license](https://docs.rs/crate/gpui/0.2.2/source/LICENSE-APACHE) and
the [analyzer notices](../THIRD_PARTY_LICENSES.md).

The table records the declared licenses of the union of normal and build
dependencies for x86_64-pc-windows-msvc and x86_64-unknown-linux-gnu, including
procedural macros. To reproduce the package lists, run `cargo tree --locked
-e normal,build --target TARGET` from this directory for each target.
Slash-separated MIT/Apache expressions in older manifests offer either license.
For self_cell, use Apache-2.0. Conjunctive notices apply together.

For binary distributions, include the selected license texts and applicable
copyright and attribution notices from the locked packages. In particular,
preserve the Blizzard and mpyq notices in hots-replay-parser, the bundled
libbzip2 license in bzip2-sys, the BoringSSL and ISC notices in ring, the
LLVM exception in ar_archive_writer, and Unicode notices for the ICU and
Unicode data dependencies. The source PR distributes no compiled binary.

| Manifest license | Locked packages |
|---|---|
| (Apache-2.0 OR MIT) AND BSD-3-Clause | encoding_rs 0.8.44 |
| (MIT OR Apache-2.0) AND Unicode-3.0 | unicode-ident 1.0.27, unicode-properties 0.1.5 |
| 0BSD OR MIT OR Apache-2.0 | adler2 2.0.1 |
| Apache-2.0 | codespan-reporting 0.12.0, command-fds 0.3.3, gethostname 1.1.0, gpui 0.2.2, gpui-macros 0.2.2, gpui_collections 0.2.2, gpui_derive_refineable 0.2.2, gpui_http_client 0.2.2, gpui_perf 0.2.2, gpui_refineable 0.2.2, gpui_semantic_version 0.2.2, gpui_sum_tree 0.2.2, gpui_util 0.2.2, gpui_util_macros 0.2.2, spirv 0.3.0+sdk-1.3.268.0, stacksafe 0.1.4, stacksafe-macro 0.1.4, sync_wrapper 1.0.3, unicode-linebreak 0.1.5 |
| Apache-2.0 / MIT | fnv 1.0.7 |
| Apache-2.0 AND ISC | ring 0.17.14 |
| Apache-2.0 OR BSL-1.0 | ryu 1.0.23 |
| Apache-2.0 OR GPL-2.0-only | self_cell 1.3.0 |
| Apache-2.0 OR ISC OR MIT | hyper-rustls 0.27.10, rustls 0.23.48, rustls-native-certs 0.8.5, rustls-pemfile 2.2.0 |
| Apache-2.0 OR MIT | async-channel 1.9.0, async-channel 2.5.0, async-executor 1.14.1, async-fs 2.3.0, async-global-executor 2.4.1, async-io 2.6.0, async-lock 3.5.0, async-net 2.0.0, async-process 2.6.0, async-signal 0.2.15, async-std 1.13.2, async-task 4.8.0, atomic-waker 1.1.2, autocfg 1.5.1, bit-set 0.8.0, bit-vec 0.8.0, blocking 1.7.0, concurrent-queue 2.5.0, const-oid 0.10.3, ctor 0.4.3, ctor-proc-macro 0.0.6, dtor 0.0.6, dtor-proc-macro 0.0.5, equivalent 1.0.3, event-listener 2.5.3, event-listener 5.4.2, event-listener-strategy 0.5.4, fastrand 1.9.0, fastrand 2.5.0, futures-lite 1.13.0, futures-lite 2.7.0, idna_adapter 1.2.2, indexmap 2.14.2, kurbo 0.11.3, multiversion_no_op 1.0.0, no_std_io2 0.9.4, object 0.39.1, parking 2.2.1, pin-project 1.2.0, pin-project-internal 1.2.0, pin-project-lite 0.2.19, polling 3.12.0, resvg 0.45.1, rustc-hash 2.1.4, serde_fmt 1.1.0, simplecss 0.2.2, smol 2.0.2, svgtypes 0.15.3, swash 0.2.10, usvg 0.45.1, utf8_iter 1.1.0, utf_types 1.0.0, uuid 1.29.3, value-bag 1.14.1, value-bag-serde1 1.14.1, waker-fn 1.2.0, yazi 0.2.2, zeno 0.3.3, zeroize 1.9.2, zeroize_derive 1.5.0 |
| Apache-2.0 WITH LLVM-exception | ar_archive_writer 0.5.5 |
| Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | linux-raw-sys 0.12.1, linux-raw-sys 0.4.15, rustix 0.38.44, rustix 1.1.6 |
| Apache-2.0/MIT | atomic 0.5.3, flume 0.11.1, pollster 0.2.5, rustc-hash 1.1.0 |
| BSD-2-Clause | arrayref 0.3.9, av1-grain 0.2.5, rav1e 0.8.1, v_frame 0.3.9 |
| BSD-2-Clause OR Apache-2.0 OR MIT | zerocopy 0.8.66, zerocopy-derive 0.8.66 |
| BSD-3-Clause | avif-serialize 0.8.9, exr 1.74.3, lebe 0.5.3, ravif 0.13.0, sha1_smol 1.0.1, subtle 2.6.1, tiny-skia 0.11.4, tiny-skia-path 0.11.4 |
| BSD-3-Clause OR Apache-2.0 | moxcms 0.8.1, pxfm 0.1.30 |
| CC0-1.0 | hexf-parse 0.2.1, tiny-keccak 2.0.2 |
| CC0-1.0 OR Apache-2.0 | imgref 1.12.3 |
| CC0-1.0 OR MIT-0 OR Apache-2.0 | dunce 1.0.5 |
| ISC | libloading 0.8.9, rustls-webpki 0.103.17, untrusted 0.9.0 |
| MIT | aligned-vec 0.6.4, arg_enum_proc_macro 0.3.4, ashpd 0.11.1, ashpd 0.12.3, async_zip 0.0.17, av-scenechange 0.14.1, blade-graphics 0.7.1, blade-macros 0.3.0, blade-util 0.3.0, built 0.8.1, bytes 1.12.2, calloop 0.13.0, cfg_aliases 0.2.2, color_quant 1.1.0, convert_case 0.4.0, core_maths 0.1.1, crunchy 0.2.4, deflate64 0.1.12, derive_more 0.99.20, dlib 0.5.3, endi 1.1.1, equator 0.4.2, equator-macro 0.4.2, fax 0.2.7, filedescriptor 0.8.3, float-cmp 0.9.0, float_next_after 1.0.0, fontconfig-parser 0.5.9, fontdb 0.16.2, fontdb 0.23.0, freetype-sys 0.20.1, generic-array 0.14.7, grid 0.18.0, h2 0.4.21, hidden-trait 0.1.2, hots-replay-parser 0.1.8, http-body 1.1.0, http-body-util 0.1.5, hyper 1.13.0, hyper-util 0.1.21, imagesize 0.13.0, is-docker 0.2.0, is-wsl 0.4.0, libm 0.2.16, loop9 0.1.5, maybe-rayon 0.1.1, mime_guess 2.0.5, mint 0.5.9, mio 1.2.3, new_debug_unreachable 1.0.6, nix 0.29.0, nix 0.31.4, nom 8.0.0, noop_proc_macro 0.3.0, oo7 0.5.0, open 5.4.5, pico-args 0.5.0, postage 0.5.0, rgb 0.8.53, rust-embed 8.14.0, rust-embed-impl 8.14.0, rust-embed-utils 8.14.0, rustybuzz 0.14.1, rustybuzz 0.20.1, schannel 0.1.30, schemars 1.2.3, schemars_derive 1.2.3, seahash 4.1.0, simd-adler32 0.3.10, simd_helpers 0.1.1, slab 0.4.12, spin 0.9.9, strict-num 0.1.1, strum 0.26.3, strum 0.27.2, strum_macros 0.26.4, strum_macros 0.27.2, synstructure 0.14.0, taffy 0.9.0, take-until 0.2.0, tiff 0.11.3, tokio 1.54.1, tokio-socks 0.5.3, tokio-util 0.7.20, tower 0.5.3, tower-layer 0.3.3, tower-service 0.3.3, tracing 0.1.44, tracing-attributes 0.1.31, tracing-core 0.1.36, try-lock 0.2.5, want 0.3.2, which 6.0.3, winnow 1.0.5, winsafe 0.0.19, x11-clipboard 0.9.3, xcursor 0.3.12, xim-ctext 0.3.0, xim-parser 0.2.2, xkbcommon 0.8.0, xmlwriter 0.1.0, y4m 0.8.0, yeslogic-fontconfig-sys 6.0.2, zbus 5.19.0, zbus_macros 5.19.0, zbus_names 4.3.5, zcheapstr 1.4.0, zed-xim 0.4.0-zed, zmij 1.0.23, zvariant 5.15.1, zvariant_derive 5.15.1, zvariant_utils 4.2.0 |
| MIT / Apache-2.0 | float-ord 0.3.2, futf 0.1.5 |
| MIT OR Apache-2.0 | aes 0.8.4, aes 0.9.4, ahash 0.8.16, aligned 0.4.3, anyhow 1.0.105, arrayvec 0.7.9, as-raw-xcb-connection 1.0.1, as-slice 0.2.1, ash 0.38.0+1.3.281, ash-window 0.13.0, async-broadcast 0.7.2, async-compression 0.4.54, async-recursion 1.2.0, async-trait 0.1.92, base64 0.22.1, bit_field 0.10.4, bitflags 2.13.2, block-buffer 0.10.4, block-buffer 0.12.2, block-padding 0.3.3, block-padding 0.4.2, bstr 1.14.0, cbc 0.1.2, cc 1.13.0, cfg-if 1.0.5, cipher 0.4.4, cipher 0.5.2, compression-codecs 0.4.49, compression-core 0.4.34, const-random 0.1.20, const-random-macro 0.1.18, cosmic-text 0.14.2, cpubits 0.1.1, cpufeatures 0.2.17, cpufeatures 0.3.1, crc32fast 1.5.6, crossbeam-deque 0.8.8, crossbeam-epoch 0.9.21, crossbeam-queue 0.3.14, crossbeam-utils 0.8.23, crypto-common 0.1.7, crypto-common 0.2.2, data-url 0.3.2, digest 0.10.7, digest 0.11.3, dirs 4.0.0, dirs 5.0.0, dirs-sys 0.3.7, dirs-sys 0.4.0, displaydoc 0.2.7, dyn-clone 1.0.20, ecb 0.2.1, either 1.19.0, enumflags2 0.7.12, enumflags2_derive 0.7.12, erased-serde 0.4.11, errno 0.3.15, euclid 0.22.14, fdeflate 0.3.7, find-msvc-tools 0.1.17, flate2 1.1.11, font-types 0.12.7, form_urlencoded 1.2.3, futures 0.3.34, futures-channel 0.3.34, futures-core 0.3.34, futures-executor 0.3.34, futures-io 0.3.34, futures-macro 0.3.34, futures-sink 0.3.34, futures-task 0.3.34, futures-util 0.3.34, getrandom 0.2.17, getrandom 0.3.4, getrandom 0.4.3, gif 0.14.2, gpu-alloc 0.6.2, gpu-alloc-ash 0.7.1, gpu-alloc-types 0.3.1, half 2.7.1, hashbrown 0.14.5, hashbrown 0.15.5, hashbrown 0.17.2, heck 0.5.0, hex 0.4.3, hkdf 0.12.4, hmac 0.12.1, home 0.5.12, http 1.6.0, httparse 1.10.1, hybrid-array 0.4.15, idna 1.1.0, image 0.25.10, image-webp 0.2.5, inout 0.1.4, inout 0.2.6, inventory 0.3.25, ipnet 2.12.3, itertools 0.14.0, itoa 1.0.19, kv-log-macro 1.0.7, lazy_static 1.5.1, libc 0.2.189, lock_api 0.4.14, log 0.4.35, lyon 1.0.19, lyon_algorithms 1.0.22, lyon_geom 1.0.20, lyon_path 1.0.19, lyon_tessellation 1.0.23, lztans 0.1.1, md-5 0.10.6, memmap2 0.9.12, mime 0.3.18, multiversion 0.8.1, multiversion-macros 0.8.1, naga 25.0.1, num 0.4.3, num-bigint 0.4.8, num-complex 0.4.6, num-derive 0.4.2, num-integer 0.1.47, num-iter 0.1.46, num-rational 0.4.2, num-traits 0.2.19, num_cpus 1.17.0, once_cell 1.21.4, openssl-probe 0.2.2, ordered-stream 0.2.0, parking_lot 0.12.5, parking_lot_core 0.9.12, paste 1.0.15, pastey 0.1.1, pathfinder_simd 0.5.7, pbkdf2 0.12.2, percent-encoding 2.3.2, pin-utils 0.1.1, piper 0.2.5, pkg-config 0.3.34, png 0.17.16, png 0.18.1, ppv-lite86 0.2.21, proc-macro-crate 3.5.0, proc-macro-error-attr2 2.0.0, proc-macro-error2 2.0.1, proc-macro2 1.0.107, profiling 1.0.18, profiling-procmacros 1.0.18, psm 0.1.32, quote 1.0.47, rand 0.8.8, rand 0.9.5, rand_chacha 0.3.1, rand_chacha 0.9.0, rand_core 0.6.4, rand_core 0.9.5, rayon 1.12.0, rayon-core 1.13.0, read-fonts 0.41.0, ref-cast 1.0.27, ref-cast-impl 1.0.27, regex 1.13.2, regex-automata 0.4.19, regex-syntax 0.8.12, roxmltree 0.20.0, roxmltree 0.21.2, rustc_version 0.4.1, rustls-pki-types 1.16.0, rustversion 1.0.23, scopeguard 1.2.0, semver 1.0.28, serde 1.0.229, serde_core 1.0.229, serde_derive 1.0.229, serde_derive_internals 0.30.0, serde_json 1.0.156, serde_repr 0.1.21, sha2 0.10.9, sha2 0.11.3, shlex 1.3.0, shlex 2.0.1, signal-hook-registry 1.4.9, simdutf8 0.1.5, siphasher 1.0.4, skrifa 0.44.0, smallvec 1.16.6, smol_str 0.2.2, socket2 0.6.5, stable_deref_trait 1.2.1, stacker 0.1.25, static_assertions 1.1.0, syn 1.0.109, syn 2.0.119, syn 3.0.10, sys-locale 0.3.2, target-features 0.1.6, tempfile 3.27.0, thiserror 1.0.69, thiserror 2.0.21, thiserror-impl 1.0.69, thiserror-impl 2.0.21, tokio-rustls 0.26.6, toml_datetime 1.1.3+spec-1.1.0, toml_edit 0.25.21+spec-1.1.0, toml_parser 1.1.7+spec-1.1.0, ttf-parser 0.20.0, ttf-parser 0.21.1, ttf-parser 0.25.1, typeid 1.0.3, typenum 1.20.1, unicase 2.10.0, unicode-bidi 0.3.18, unicode-script 0.5.9, unicode-segmentation 1.13.3, unicode-width 0.2.3, url 2.5.9, utf-8 0.7.6, weezl 0.1.12, windows 0.61.3, windows-collections 0.2.0, windows-core 0.61.2, windows-future 0.2.1, windows-implement 0.60.2, windows-interface 0.59.3, windows-link 0.1.3, windows-link 0.101.0, windows-link 0.2.1, windows-numerics 0.2.0, windows-registry 0.4.0, windows-registry 0.5.3, windows-result 0.3.4, windows-strings 0.3.1, windows-strings 0.4.2, windows-sys 0.101.0, windows-sys 0.52.0, windows-sys 0.61.2, windows-targets 0.52.6, windows-targets 0.53.5, windows-threading 0.1.0, windows_x86_64_msvc 0.52.6, windows_x86_64_msvc 0.53.1, x11rb 0.13.2, x11rb-protocol 0.13.2, zed-font-kit 0.14.1-zed, zed-reqwest 0.12.15-zed |
| MIT OR Apache-2.0 OR Zlib | raw-window-handle 0.6.2, xkeysym 0.2.1, zune-core 0.5.4, zune-inflate 0.2.54, zune-jpeg 0.5.15 |
| MIT OR Zlib OR Apache-2.0 | miniz_oxide 0.8.9, miniz_oxide 0.9.1 |
| MIT/Apache-2.0 | bitflags 1.3.2, bitstream-io 4.10.0, bzip2 0.4.4, bzip2-sys 0.1.13+1.0.8, core_detect 1.0.0, etagere 0.2.15, filetime 0.2.30, mac 0.1.1, num-bigint-dig 0.8.6, pathfinder_geometry 0.5.1, qoi 0.4.1, quick-error 2.0.1, rangemap 1.9.0, serde_json_lenient 0.2.4, serde_urlencoded 0.7.1, svg_fmt 0.4.5, tendril 0.4.3, unicode-bidi-mirroring 0.2.0, unicode-bidi-mirroring 0.4.0, unicode-ccc 0.2.0, unicode-ccc 0.4.0, unicode-vo 0.1.0, version_check 0.9.5, winapi 0.3.9, xattr 0.2.3, zed-async-tar 0.5.0-zed |
| Unicode-3.0 | icu_collections 2.4.0, icu_locale_core 2.4.0, icu_normalizer 2.4.0, icu_normalizer_data 2.4.0, icu_properties 2.4.0, icu_properties_data 2.4.0, icu_provider 2.4.0, litemap 0.8.3, potential_utf 0.1.6, tinystr 0.8.5, writeable 0.6.4, yoke 0.8.4, yoke-derive 0.8.4, zerofrom 0.1.8, zerofrom-derive 0.1.8, zerotrie 0.2.5, zerovec 0.11.9, zerovec-derive 0.11.7 |
| Unlicense OR MIT | aho-corasick 1.1.5, byteorder 1.5.1, byteorder-lite 0.1.0, globset 0.4.22, memchr 2.8.4, termcolor 1.4.1, winapi-util 0.1.11 |
| Unlicense/MIT | same-file 1.0.6, walkdir 2.5.1 |
| Zlib | foldhash 0.1.5, foldhash 0.2.0, nanorand 0.7.0, slotmap 1.1.1 |
| Zlib OR Apache-2.0 OR MIT | bytemuck 1.25.2, bytemuck_derive 1.12.1, tinyvec 1.13.3 |

Additional top-level notice files included by the publishers:

- cfg_aliases 0.2.2: `NOTICES.md`
- hots-replay-parser 0.1.8: `THIRD_PARTY_LICENSES`
- ring 0.17.14: `third_party`
- simd_helpers 0.1.1: `THIRD_PARTY_NOTICES.md`

The Linux font dependency uses dirs 5.0.0 and dirs-sys 0.4.0 to retain a
permissively licensed dependency chain. The desktop lock also selects libc
0.2.189 because GPUI's transitive xattr 0.2.3 still needs the Linux ENOATTR
alias removed in libc 0.2.190.
