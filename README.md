# Spitzli Cloud SDK

The Rust provider interfaces and Protobuf contracts used by the Spitzli Cloud
Greenfield providers. This workspace contains the `provider` and `wire`
crates and the source descriptors for hosting, identity, queue and plugin
control. Pin dependencies to a revision of this repository when building a
standalone provider.

```sh
cargo test --locked --workspace
```

See [Spitzli Cloud documentation](https://docs.spitzli.cloud/) for the Core
runtime and installation requirements.

Source changes start in [Spitzli Cloud Core](https://github.com/spitzli/cloud) (crates/provider and crates/wire). This repository provides independently consumable release snapshots.

Application and extension authors can import the public Cloud schema from
[buf.build/spitzli/cloud](https://buf.build/spitzli/cloud), pinned by commit in
their Buf configuration.
