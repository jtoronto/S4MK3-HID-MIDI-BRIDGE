# 0.6.0-beta.1 release preparation — 2026-12-13

Windows rebuilt 2026-12-14 from `4430cfc` with the MIDI startup changes
and the updated OSC loop refresh explanation.
The Mac downloads retain the previous profile-aligned build. Build 10,
numeric version 0.6.0, release ID `0.6.0-beta.1`. No tag or publication.
The download set in `dist/release-0.6.0-beta.1/` has five files in the
platform folders and one shared `SHA256SUMS` for their download names.

| Download | SHA-256 |
| --- | --- |
| `S4-MK3-Bridge-0.6.0-beta.1-macOS-Apple-Silicon.dmg` | `0a652504d148c470bf3d4189ea785a905c6611894c5077a6d49491334cadf241` |
| `S4-MK3-Bridge-0.6.0-beta.1-macOS-Apple-Silicon.zip` | `15ba51459e31e4f2249b280147569a8ee5e970cef02322d3b15e80f5f7b7221d` |
| `S4-MK3-Bridge-0.6.0-beta.1-win-x64-Setup.exe` | `ae7be9a66a62551650c892fba17dcbcc9b66acfa035c9b00fd6adf457d52852e` |
| `S4-MK3-Bridge-0.6.0-beta.1-win-x64.zip` | `cfd16fbdddaa4b8dd9ba4a5fac0ad07728314d2be57fa5e4a0f09134949b4f73` |
| `S4-MK3-Bridge-0.6.0-beta.1-win-x64-source.tar.gz` | `ac1b49d6b08445e213cbf743806bc5bda7d3e8368a070f4e522038ee3b1c1c61` |

## Checks

- OSC wording rebuild: only `BridgeTab.cs` differed among the 403 project
  inputs. The extracted source matched `4430cfc`, and the compiled
  `S4Bridge.dll` contained the complete help text. Only that DLL, its PDB
  and the Rust license inventory changed among the 627 runtime entries.
- Earlier release checks (not repeated for the wording rebuild):
  Rust 1.88.0 formatting, strict all-target/all-feature Clippy, locked
  all-target build and 834 tests passed. Swift: 99 passed. Windows host
  on macOS: 161 passed, plus five probe tests, four real generator exports, 53 packager
  tests and build-script argument checks. Both platforms' djay 6 mapping
  names are `Traktor Kontrol S4 MK3 Bridge 0.6.0-beta.1`.
- Fresh Mac settings select djay 6; saved djay 5 settings reload unchanged.
  Both Windows mappings were byte-identical to the previous candidate
  with `Traktor S4 MK3 Bridge (BLOOP)`. A Windows mapping for the previous name needs a
  new import. Verify the renamed endpoint on Windows, including upgrade
  from the previous device name and a clean djay launch after Bridge: ready.
- Mac: normal `CARGO_PROFILE_RELEASE_STRIP=none bash macos/build-app.sh`
  with separate output and target folders. Verified both arm64 executables,
  plist and mappings, ad-hoc signatures, ZIP integrity and extracted bundle
  equality, DMG checksum and offline screen previews. `hdiutil` warned that
  the image creation syntax is deprecated; creation and verification passed.
- Windows: the release host now prepares MIDI input before publishing the
  endpoint for Full Direct HID and NI Bridge. Three launch checks failed
  with the old default and passed with the new one. The host uses the exact
  `x86_64-pc-windows-gnu` worker from the [attended Direct HID trial](../../windows/validation/midi-startup-2026-12-14.md),
  SHA-256 `dc0f223da35443d7a9ad57bfd740ec9234355082f7237af1a5563d6125c93060`.
  Both starts received correct deck state with djay open. The operator
  confirmed PLAY and FX lights. The original zero-message incident remains
  unexplained; the delayed probe demonstrated a separate missed-state case.
- The source companion includes 403 project inputs and `BUILD-WINDOWS.md`.
  Checked all 171 Rust archive hashes and retained the 24 NuGet and eight
  framework pack records. Updated the project and vendored Mio archive
  references. All 593 source checksums passed after extraction.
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
used an earlier engine. The attended startup trial used the experimental
host. The rebuilt release host and installer have not run on Windows;
NI Bridge startup, screens, motors and audio remain unverified on this build.
