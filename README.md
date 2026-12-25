<p align="center">
  <img src="packaging/android/res/drawable-nodpi/moonlit_launcher.jpg" width="128" height="128" alt="Moonlit Launcher icon" />
</p>

<h1 align="center">Moonlit Launcher</h1>

<p align="center">
  A Moonlit-themed Android launcher and native Rust client for Minecraft: Java Edition 26.3.
</p>

<p align="center">
  <a href="https://github.com/sonpieeeotenfrrr-gif/Moonlit-launcher-/actions/workflows/android-dev.yml">
    <img src="https://img.shields.io/badge/Android-dev%20APK-7C4DFF?logo=android&logoColor=white" alt="Android dev APK workflow" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-4527A0" alt="MIT License" />
  </a>
</p>

> **Development build:** Moonlit is under active development. The in-game Moonlit
> menu opens with **K** and currently contains the Visual, Capes, Optimizer,
> Emotes, and Settings tabs as a UI shell. Those tabs do not have working feature
> controls yet.

## What’s here

- A Moonlit-themed Android launcher with Play, Mods, Resource Packs, Shaders,
  Installed, Settings, and Skins areas.
- A native Rust game client using `wgpu`; Android game resources are prepared
  from official downloads by the build process and installed on the device.
- An in-game Moonlit menu shell, opened and closed with **K** or closed with
  **Esc**. Its five tabs are placeholders, not implemented capes, emotes,
  optimizer, visual, or settings features.
- Android dev APK builds for `arm64-v8a` through
  [GitHub Actions](https://github.com/sonpieeeotenfrrr-gif/Moonlit-launcher-/actions/workflows/android-dev.yml).
  The workflow publishes an APK artifact when a build succeeds.

The launcher also retains supported Horizon Android features such as native
`.hmod` content, resource packs, shader packs, skins, single-player worlds, and
Java multiplayer. Feature availability depends on the platform, build, and
device. Regular Java mod JARs (including Fabric/Forge mods) are not executable
as native `.hmod` packages.

## Get a development APK

1. Open the [Android dev APK workflow](https://github.com/sonpieeeotenfrrr-gif/Moonlit-launcher-/actions/workflows/android-dev.yml).
2. Choose a successful run on the `android` branch.
3. Download the `horizon-dev-*-arm64-v8a` artifact and install the APK on a
   compatible ARM64 Android device.

These are experimental development builds, not a stable release. The APK is
packaged under the Horizon Android application identity and installs as a
separate dev app. Worlds and accounts are not copied from another app
installation.

## Build from source

The Android build requires Rust 1.95, Python 3.11+, Android SDK platform 35,
Android build tools 35.0.0, NDK 28.2.13676358, a JDK, and Gradle 8.14.
Install the Rust target for the ABI you want to build, then prepare the
generated game tables and build the public development APK:

```sh
rustup target add aarch64-linux-android
python3 tools/android_prepare.py
python3 tools/android_build.py --abi arm64-v8a --public --profile fast
```

The APK is written to
`.local/android/apk/arm64-v8a/horizon-android-public.apk`. Other supported
targets are `x86_64`, `armeabi-v7a`, and `x86`; see the
[Android build guide](docs/android.md) for prerequisites, ABI details, and
additional build and validation commands.

The dev workflow uses Cargo’s optimized `fast` profile without ThinLTO to
reduce build time. A public release build defaults to the fully optimized
`release` profile.

## Checks

Run the Android source/package checks and compile the client with:

```sh
python3 tools/check_public_tree.py
python3 -m unittest discover -s tests -p 'test_android_release_audit.py'
cargo check -p horizon-client --lib --no-default-features
```

## Project background and legal

Moonlit Launcher is based on the open-source Horizon Android project. See
[CONTRIBUTING_ANDROID.md](CONTRIBUTING_ANDROID.md) for Android contribution
guidance and [docs/android.md](docs/android.md) for platform documentation.

The code is licensed under the [MIT License](LICENSE). Minecraft is a trademark
of Mojang Synergies AB; this project is not affiliated with, endorsed by, or
associated with Mojang or Microsoft. Public builds do not include proprietary
Minecraft game files; the client obtains required game resources from official
sources.
