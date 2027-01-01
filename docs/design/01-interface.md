# 01 Interface

## What is matched

Every public item of dtoa-short 0.4.0, with the same names, paths, signatures, derives and
`Display` texts: `Notation`, `Error`, `DtoaResult`, `Floating` (`write`, `write_unchecked`) and
`write`. The 0.3.5 interface, which `cssparser` (dtoa-short's main dependent) still requires with
`dtoa-short = "0.3"`, is `figtrim::v0_3`. The item-by-item table is [../COMPAT.md](../COMPAT.md).

## Migrating

0.4 users rename the dependency and change nothing else:

```toml
[dependencies]
dtoa-short = { package = "figtrim", version = "=0.1.0" }
```

0.3 users point the same name at the module:

```rust
use figtrim::v0_3 as dtoa_short;
```

## Deliberate differences

- `Floating`'s supertrait is a private sealing trait instead of `dtoa::Float`, so figtrim has no
  dependencies. Calling the methods and naming `Floating` in bounds work unchanged.
- `rust-version = "1.65"`; dtoa-short declares none and needs 1.68 through `dtoa` 1.0.11.

Nothing else differs, including the quirks listed at the end of COMPAT.md.
