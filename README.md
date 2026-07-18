# eip55-checksum

EIP-55 checksum casing for 20-byte hex addresses, implemented with the Rust standard library. The tool accepts addresses with or without a `0x` prefix and prints the mixed-case form expected by EIP-55.
The binary accepts one address as a positional argument or a stream of addresses through `--stdin`.

## Quick start

```
cargo run -- 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

```text
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

For batch input, pipe one address per line:

```text
$ printf '0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed\n0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359\n' | cargo run -- --stdin
0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

## How it works

1. Validate that the address body is exactly 40 hexadecimal characters.
2. Lowercase the body and hash it with Keccak-256.
3. Walk the lowercase body and uppercase each alphabetic character whose corresponding hash nibble is 8 or greater.
4. Return the result with a `0x` prefix.

The Keccak implementation is local to the crate and uses only `std`.

## CLI reference

| Command | Behaviour |
| --- | --- |
| `address-checksum <address>` | Checksum one address. |
| `address-checksum checksum <address>` | Explicit subcommand form. |
| `address-checksum --stdin` | Read one address per line from stdin. |
| `address-checksum --help` | Print usage text. |

Exit codes: `0` on success, `1` on invalid input, `2` on malformed CLI arguments.

## Output format

Successful output is a single `0x`-prefixed address with EIP-55 casing. Blank lines from stdin are ignored. Invalid lines are reported on stderr and processing continues; the final exit code is `1` if any line failed.

## Project layout

- `src/main.rs` contains the command-line entry point and stdin loop.
- `src/checksum.rs` validates and cases addresses.
- `src/keccak.rs` implements Keccak-256.
- `tests/checksum.rs` covers EIP-55 vectors and Keccak output.

## Development and tests

```
cargo test
cargo check
```

The crate has no dependencies and no build script.

## Limitations and license

This tool checksums address strings only. It does not validate EIP-55 checksums on input, resolve names, or talk to a node. Released under the MIT license.
