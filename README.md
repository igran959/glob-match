# glob-match

A small std-only Rust exercise for matching slash-separated paths against glob patterns. It supports `*`, `?`, character classes, `**`, and `{a,b}` brace alternatives.

Matching is case-sensitive. `**` matches zero or more path segments, so `src/**/*.rs` also matches `src/lib.rs`. Invalid patterns return a non-zero exit status.

```sh
cargo run -- 'src/**/*.rs' --root .
```
