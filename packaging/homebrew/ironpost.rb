class Ironpost < Formula
  desc "Local tool-call firewall for shell, file, and network calls"
  homepage "https://david-engelmann.github.io/ironpost/"
  version "0.4.0"
  license "MIT"

  # Placeholder formula updated automatically from SHA256SUMS.txt when v0.4.0 cuts.
  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/ironpost/releases/download/v0.4.0/ironpost-v0.4.0-aarch64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    else
      url "https://github.com/david-engelmann/ironpost/releases/download/v0.4.0/ironpost-v0.4.0-x86_64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/ironpost/releases/download/v0.4.0/ironpost-v0.4.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    else
      url "https://github.com/david-engelmann/ironpost/releases/download/v0.4.0/ironpost-v0.4.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  def install
    bin.install "ironpost"
  end

  test do
    assert_match "ironpost #{version}", shell_output("#{bin}/ironpost --version")
  end
end
