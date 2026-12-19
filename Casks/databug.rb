# Homebrew cask for macOS. This repository is its own tap:
#   brew install --cask hayes-roach/databug/databug
# after `brew tap hayes-roach/databug https://github.com/hayes-roach/DataBug`.
# The release workflow updates the version and checksum (.github/scripts/packages.py).
cask "databug" do
  version "0.36.0"
  sha256 "195c42cf8c5dd58fd9f105b9a3e91478b6014fb1845060a3bf3c50ef0b1af4f9"

  url "https://github.com/hayes-roach/DataBug/releases/download/v#{version}/DataBug-macos-universal.dmg"
  name "DataBug"
  desc "Fast, native database client for SQL and NoSQL"
  homepage "https://hayes-roach.github.io/DataBug/"

  livecheck do
    url :url
    strategy :github_latest
  end

  # DataBug offers its own updates (Update to X.Y.Z in the toolbar)
  auto_updates true
  depends_on macos: ">= :big_sur"

  app "DataBug.app"
  binary "#{appdir}/DataBug.app/Contents/MacOS/databug"

  zap trash: [
    "~/Library/Application Support/dev.DataBug.DataBug",
    "~/Library/Caches/dev.DataBug.DataBug",
    "~/Library/Preferences/dev.databug.DataBug.plist",
    "~/Library/Saved Application State/dev.databug.DataBug.savedState",
  ]
end
