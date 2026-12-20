# Homebrew formula for Linux (macOS uses the cask in Casks/databug.rb).
# This repository is its own tap:
#   brew install hayes-roach/databug/databug
# after `brew tap hayes-roach/databug https://github.com/hayes-roach/DataBug`.
# The release workflow updates the version and checksum (.github/scripts/packages.py).
class Databug < Formula
  desc "Fast, native database client for SQL and NoSQL"
  homepage "https://hayes-roach.github.io/DataBug/"
  url "https://github.com/hayes-roach/DataBug/releases/download/v0.38.0/DataBug-linux-x86_64.tar.gz"
  version "0.38.0"
  sha256 "433311da816f3cc5b8efaaeca5e084330ef8689b4d135f44edaba9b8b2920870"
  license "Apache-2.0"

  livecheck do
    url :stable
    strategy :github_latest
  end

  depends_on arch: :x86_64
  depends_on :linux
  depends_on "krb5"

  def install
    bin.install "databug"
    (share/"applications").install "databug.desktop"
    (share/"icons/hicolor/256x256/apps").install "databug.png"
  end

  test do
    assert_match "databug #{version}", shell_output("#{bin}/databug --version")
  end
end
