# whoami-cli

Print your public IP, approximate location, and ISP.

```sh
cargo run --quiet
```

Use a stable Rust toolchain with edition 2024 support. Each run makes an
HTTPS request to ipwho.is, which receives your public IP. This is not a
local-only tool. Failed lookups exit with status 1.
