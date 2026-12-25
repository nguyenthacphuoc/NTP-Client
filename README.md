<div align="center">

<img src=".github/media/RepoBanner.png" alt="Repository Banner" />

# NTP Client
This is a fork of [Polyfrost/OneLauncher](https://github.com/Polyfrost/OneLauncher), renamed NTP Client.

NTP Client is an open-source Minecraft launcher based on OneClient and its core backend. Original copyright and attribution notices are retained.

This fork remains licensed under GPL-3.0-only; see [LICENSE](./LICENSE). The original project is [Polyfrost/OneLauncher](https://github.com/Polyfrost/OneLauncher).

</div>

## Installing

You can install the latest release of NTP Client from [GitHub releases](https://github.com/nguyenthacphuoc/NTP-Client/releases/latest).

| Windows (x86_64 & ARM64) | macOS (Intel & Apple Silicon) | Linux (x86_64)                                          |
|--------------------------|-------------------------------|---------------------------------------------------------|
| Installer 🔄      | DMG 🔄                        | AppImage 🔄                                             |
|                  | App Bundle 🔄                 | DEB                                                     |
|                  |                               | RPM                                                     |
|                  |                               | *[RPM (COPR)](https://copr.fedorainfracloud.org/coprs/polyfrost/OneClient/) 🔄 |
|                  |                               | [AUR](https://aur.archlinux.org/packages/oneclient-bin)|
|                  |                               | Flatpak|

> 🔄 = Has support for autoupdating built-in

<details>

<summary><h3>Flatpak Installation</h3></summary>

On most big distros, you can just double-click the .flatpak file to install it. You can also:
1. First, navigate to the folder the .flatpak was downloaded in: (e.g. Downloads)
```
cd Downloads
```
2. You can then install the package: (change filename with the one you downloaded)
```
flatpak install ./OneClient_2.11.0_linux_x86_64.flatpak 
```
</details>
<details>

<summary><h3>COPR Installation</h3></summary>

On supported distributions (RHEL, Fedora, etc.), you can make use of the Fedora COPR instead of using the AppImage or manually installing the RPM file.
1. First, you have to enable the repository:
```
sudo dnf copr enable polyfrost/OneClient
```
2. You can then install the package:
```
sudo dnf install oneclient-bin
```

</details>

## Contributing

We welcome contributions! Please read our [contributing guidelines](CONTRIBUTING.md) before getting started.


### Requirements

The project targets **Rust 1.97** or later. You can install Rust via [rustup](https://rustup.rs/).


### Building & Running

```sh
# Run the app
cargo run -p oneclient_app

# Build a release binary
cargo build -p oneclient_app --release
```

### Local free shop

The built-in catalog is [`config/shop_catalog.json`](./config/shop_catalog.json). To override it at runtime, place a catalog with the same structure in the launcher configuration folder. On Windows the release configuration folder is `%APPDATA%\nguyenthacphuoc\NTPClient`.

Each item uses a unique `id`, `name`, `description`, a `category` (`cape`, `wings`, `hat`, `badge`, or `theme`), `price: 0`, `free: true`, `unlocked: true`, and an `asset` reference. Use `placeholder:vector/cape-wave` for the built-in vector-style placeholder, or a safe relative path such as `shop_assets/cape.png` to load a local PNG/JPEG/WebP beside the catalog. Remote URLs and paths that escape the configuration folder are rejected. GLTF paths can be listed for future use but currently display the vector placeholder. Paid or locked entries are rejected. Equipped item IDs are saved locally in `shop_equipped.json`.


### Packaging / Releasing

Installers are produced with [**cargo-packager**](https://github.com/crabnebula-dev/cargo-packager)
(the standalone bundler spun out of the Tauri bundler). Config lives in
[`packages/oneclient_app/Cargo.toml`](./packages/oneclient_app/Cargo.toml) under
`[package.metadata.packager]`.

```sh
cargo install cargo-packager --locked

# Build the binary, then bundle it for the current OS:
cargo build --release -p oneclient_app
cargo packager --release -p oneclient_app --formats <targets>
#   Windows: nsis      macOS: app,dmg      Linux: deb,appimage
```


### Versioning

The workspace shares a single version, defined in the root [`Cargo.toml`](./Cargo.toml) under `[workspace.package]`.

Versions and release notes come from [Knope](https://knope.tech) change files in [`.changeset/`](./.changeset).
Add one per user-facing change with `knope document-change` (installed via `cargo install knope`). The
`OneClient Release Build` workflow consumes them, bumps the version, writes [`CHANGELOG.md`](./CHANGELOG.md),
and uses the new entry as the GitHub release body, which is what the launcher's changelog page shows.


## Code signing

This program uses free code signing provided by [SignPath.io](https://signpath.io?utm_source=foundation&utm_medium=github&utm_campaign=0install), and a certificate by the [SignPath Foundation](https://signpath.org?utm_source=foundation&utm_medium=github&utm_campaign=0install). We thank them very much to their contributions to OSS software!
