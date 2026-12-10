class Ironpost < Formula
  desc "Local tool-call firewall for shell, file, and network calls"
  homepage "https://david-engelmann.github.io/ironpost/"
  version "0.4.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/ironpost/releases/download/v0.4.0/ironpost-v0.4.0-aarch64-apple-darwin.tar.gz"
      sha256 "328d5b743fce9ed4bac967debf9b9564b8600670af90613143192e9a2261b162"
    end
    on_intel do
      url "https://github.com/david-engelmann/ironpost/releases/download/v0.4.0/ironpost-v0.4.0-x86_64-apple-darwin.tar.gz"
      sha256 "f3a427dd7255d6800d86d6833fe29294a407107b1b79366bd512b0b58c2b23e7"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/ironpost/releases/download/v0.4.0/ironpost-v0.4.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "ccdeedea852e52d2708445f31a52883f778d0972ea74325a7179f42b2cb67fd2"
    end
    on_intel do
      url "https://github.com/david-engelmann/ironpost/releases/download/v0.4.0/ironpost-v0.4.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "4fdb2bd5fcac5c4c39d77ee4653d8e3a7efba5658bce7b924ab6f30e28b79f56"
    end
  end

  def install
    bin.install "ironpost"
  end

  test do
    assert_match "ironpost #{version}", shell_output("#{bin}/ironpost --version")
  end
end
