# 0.6.0-beta.1 release preparation — 2026-12-13

Refreshed 2026-12-14 from `69f2507` plus release, profile and endpoint edits. Build 10,
numeric version 0.6.0, release ID `0.6.0-beta.1`. No tag or publication.
The download set in `dist/release-0.6.0-beta.1/` has five files in the
platform folders and one shared `SHA256SUMS` for their download names.

| Download | SHA-256 |
| --- | --- |
| `S4-MK3-Bridge-0.6.0-beta.1-macOS-Apple-Silicon.dmg` | `0a652504d148c470bf3d4189ea785a905c6611894c5077a6d49491334cadf241` |
| `S4-MK3-Bridge-0.6.0-beta.1-macOS-Apple-Silicon.zip` | `15ba51459e31e4f2249b280147569a8ee5e970cef02322d3b15e80f5f7b7221d` |
| `S4-MK3-Bridge-0.6.0-beta.1-win-x64-Setup.exe` | `45ad68f3d50360a3daa6798d6fe989f138c8ce5cca7b24b7dd7ed84f97e656b2` |
| `S4-MK3-Bridge-0.6.0-beta.1-win-x64.zip` | `b51c79a4bc014ca2dab95399831e7f674694a215d046f2d12405afb636f2dcfb` |
| `S4-MK3-Bridge-0.6.0-beta.1-win-x64-source.tar.gz` | `3ce87b46dac135118002762d706fdd4479d719ced6c0f4d9b0531a6718fb7803` |

## Checks

- Rust 1.88.0: formatting, strict all-target/all-feature Clippy, locked
  all-target build and 832 tests passed. Swift: 99 passed. Windows host
  on macOS: 156 passed, plus four real generator exports, 53 packager
  tests and build-script argument checks. Both platforms' djay 6 mapping
  names are `Traktor Kontrol S4 MK3 Bridge 0.6.0-beta.1`.
- Fresh Mac settings select djay 6; saved djay 5 settings reload unchanged.
  Both Windows mappings changed only `endpointName` to `Traktor S4 MK3
  Bridge (BLOOP)`. Both Mac mapping files were byte-identical to the
  previous candidate. A Windows mapping for the previous name needs a
  new import. Verify the renamed endpoint on Windows, including upgrade
  from the previous device name and a clean djay launch after Bridge: ready.
- Mac: normal `CARGO_PROFILE_RELEASE_STRIP=none bash macos/build-app.sh`
  with separate output and target folders. Verified both arm64 executables,
  plist and mappings, ad-hoc signatures, ZIP integrity and extracted bundle
  equality, DMG checksum and offline screen previews. `hdiutil` warned that
  the image creation syntax is deprecated; creation and verification passed.
- Windows: the former MSVC tool tree was unavailable. Cross-built the
  `x86_64-pc-windows-gnu` engine with LLVM-MinGW 20260922 UCRT. PE imports
  showed no separate compiler runtime DLL requirement. Engine SHA-256:
  `12c29b619538c560ba4fb80fefa7163d6029366a291d81f742005f40adad685d`.
  The source companion's `BUILD-WINDOWS.md` records the actual commands.
  Verified 402 project inputs, 171 target graph packages, 24 NuGet and
  eight framework pack records. Updated the GNU target crate and notices;
  excluded `Windows.Devices.Midi2.pdb` before inventory. All 593 source
  checksums passed after extraction.
- Packaged the self-contained Windows host with the inventory and both
  BLOOP mappings. Inno Setup 7.1.1 used that exact ZIP. Independent
  extraction with innounp 2.72.0 matched all 627 manifest entries and
  the manifest itself, without extra or missing payload files. All five
  shared download hashes and the Windows sidecars verified.

## Before publication

Review `MAINTAINER-REVIEW.md` in the source bundle. This is not licensing
sign-off. Windows binaries are unsigned; the Mac app is not Developer ID
signed or notarized. Test native install, upgrade, saved settings and mapping
preservation, Windows uninstall, and both launch orders and modes on the S4.
The [Windows shakedown](../../windows/validation/djay6-shakedown-2026-12-13.md)
used an earlier engine, not this GNU build. No native Windows execution,
physical screen, motor or audio acceptance is claimed for these artifacts.
