# Package manager manifests

Every release updates these files: the `packages` job in `.github/workflows/release.yml` runs `.github/scripts/packages.py` with the release's `SHA256SUMS.txt` and commits the result to `main` as `chore(packaging): vX.Y.Z`. To run it by hand:

```sh
gh release download v0.35.0 --pattern SHA256SUMS.txt
python3 .github/scripts/packages.py 0.35.0 2026-12-16 "$(git rev-parse v0.35.0^{commit})" SHA256SUMS.txt
```

| Channel | Files | Status |
|---|---|---|
| Homebrew tap (macOS cask, Linux formula) | `Casks/databug.rb`, `Formula/databug.rb` at the repository root | Live: this repository is the tap |
| Scoop bucket | `bucket/databug.json` at the repository root | Live: this repository is the bucket |
| WinGet | `packaging/winget/` | Submit the first version by hand, then the `winget` job opens each update |
| AUR | `packaging/aur/` | Create `databug-bin` by hand, then the `aur` job pushes each update |
| Flathub | `packaging/flatpak/` | Submit by hand; Flathub's own bot then follows new releases |

Homebrew's main repositories (homebrew-core, homebrew-cask) and Scoop's Extras bucket take apps once they're well known (Homebrew asks for 75+ GitHub stars), so the tap and bucket here come first.

## WinGet

The first version goes in by pull request to [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs):

1. Fork `microsoft/winget-pkgs`.
2. Copy the three files in `packaging/winget/` to `manifests/h/HayesRoach/DataBug/<version>/` in your fork.
3. Optionally check them on Windows: `winget validate --manifest <folder>`, then `winget install --manifest <folder>`.
4. Open the pull request; Microsoft's bots test the installer and a moderator merges it.

From then on, add a `WINGET_TOKEN` secret (a classic GitHub token with the `public_repo` scope, from the account with the fork) and each release opens its WinGet pull request.

## AUR

1. Make an account on [aur.archlinux.org](https://aur.archlinux.org) and add an SSH public key to it.
2. Publish the package once:
   ```sh
   git clone ssh://aur@aur.archlinux.org/databug-bin.git
   cp packaging/aur/PKGBUILD packaging/aur/.SRCINFO databug-bin/
   cd databug-bin && git add PKGBUILD .SRCINFO && git commit -m "Initial upload: databug-bin 0.35.0" && git push
   ```
   On Arch, `makepkg -si` in that folder builds and installs it first, and `makepkg --printsrcinfo > .SRCINFO` regenerates `.SRCINFO` after editing the PKGBUILD.
3. Add the private key as the `AUR_SSH_PRIVATE_KEY` secret, and each release pushes its update.

## Flathub

Flathub builds from source, so the Rust crates are listed for its offline build:

1. Generate `cargo-sources.json` from the tagged `Cargo.lock` with [flatpak-cargo-generator](https://github.com/flatpak/flatpak-builder-tools/tree/master/cargo):
   ```sh
   python3 flatpak-cargo-generator.py Cargo.lock -o packaging/flatpak/cargo-sources.json
   ```
2. Build and run it locally:
   ```sh
   flatpak install flathub org.freedesktop.Sdk//24.08 org.freedesktop.Sdk.Extension.rust-stable//24.08
   flatpak-builder --user --install --force-clean build packaging/flatpak/io.github.hayes_roach.DataBug.yml
   flatpak run io.github.hayes_roach.DataBug
   ```
3. Check the metadata: `flatpak run --command=flatpak-builder-lint org.flatpak.Builder manifest packaging/flatpak/io.github.hayes_roach.DataBug.yml`.
4. Submit following [Flathub's guide](https://docs.flathub.org/docs/for-app-authors/submission): a pull request to `flathub/flathub` (branch `new-pr`) with the manifest, `cargo-sources.json` and the metainfo. The ID `io.github.hayes_roach.DataBug` is verified through this GitHub account.
