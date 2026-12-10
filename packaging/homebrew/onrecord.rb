class Onrecord < Formula
  desc "Append-only self-verifying claim store for cross-session agent memory"
  homepage "https://david-engelmann.github.io/onrecord/"
  version "0.1.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/onrecord/releases/download/v0.1.0/onrecord-aarch64-apple-darwin.tar.gz"
      sha256 "PENDING_RELEASE_SHA256"
    else
      url "https://github.com/david-engelmann/onrecord/releases/download/v0.1.0/onrecord-x86_64-apple-darwin.tar.gz"
      sha256 "PENDING_RELEASE_SHA256"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/onrecord/releases/download/v0.1.0/onrecord-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "PENDING_RELEASE_SHA256"
    else
      url "https://github.com/david-engelmann/onrecord/releases/download/v0.1.0/onrecord-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "PENDING_RELEASE_SHA256"
    end
  end

  def install
    bin.install "onrecord"
    man1.install "man/onrecord.1"
    bash_completion.install "completions/onrecord.bash" => "onrecord"
    zsh_completion.install "completions/_onrecord"
    fish_completion.install "completions/onrecord.fish"
  end

  test do
    assert_match "onrecord #{version}", shell_output("#{bin}/onrecord --version")
  end
end
