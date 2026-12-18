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
| WinGet | `packaging/winget/` | Submit each version by pull request to microsoft/winget-pkgs; the files here are kept up to date |

Homebrew's main repositories (homebrew-core, homebrew-cask) and Scoop's Extras bucket take apps once they're well known (Homebrew asks for 75+ GitHub stars), so the tap and bucket here come first.

## WinGet

The first version goes in by pull request to [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs):

1. Fork `microsoft/winget-pkgs`.
2. Copy the three files in `packaging/winget/` to `manifests/h/HayesRoach/DataBug/<version>/` in your fork.
3. Optionally check them on Windows: `winget validate --manifest <folder>`, then `winget install --manifest <folder>`.
4. Open the pull request; Microsoft's bots test the installer and a moderator merges it.

Later versions go in the same way, from the updated files here, or with [Komac](https://github.com/russellbanks/Komac): `komac update HayesRoach.DataBug --version <version> --urls <setup.exe URL> --submit`.
