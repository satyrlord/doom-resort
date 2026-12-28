# wgpu-hal 23.0.1

The game uses the [published wgpu-hal 23.0.1 source](https://crates.io/crates/wgpu-hal/23.0.1)
with the [upstream fix for Windows software adapters](https://github.com/gfx-rs/wgpu/pull/6843).
The [Cargo patch](../../Cargo.toml) keeps the renderer compatible with Bevy 0.15.
The original archive has this SHA-256 checksum.

```text
89364b8a0b211adc7b16aeaf1bd5ad4a919c1154b44c9ce27838213ba05fd821
```

The [DXGI filter](src/auxil/dxgi/factory.rs) keeps the software adapter.
It excludes a duplicate that Windows can report as an integrated graphics card.

The local copy contains the library, build script, manifest and licenses.
The manifest omits the examples and uses `cfg_aliases` 0.2 for Rust configuration checks.
The source also wraps long lines, declares a Vulkan return lifetime and removes
an unused DirectX register increment.

The [MIT](LICENSE.MIT) and [Apache 2.0](LICENSE.APACHE) licenses apply as specified
in the [manifest](Cargo.toml).
Remove this copy and the Cargo patch when the engine uses a release that includes the fix.
