class Onrecord < Formula
  desc "Append-only self-verifying claim store for cross-session agent memory"
  homepage "https://david-engelmann.github.io/onrecord/"
  version "0.1.0"
  license "MIT"

  on_macos do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/onrecord/releases/download/v0.1.0/onrecord-aarch64-apple-darwin.tar.gz"
      sha256 "175b55169f18bbcf2bc41d62927caed5439d1b1139fe0fbd862c9a72fdb7ca26"
    else
      url "https://github.com/david-engelmann/onrecord/releases/download/v0.1.0/onrecord-x86_64-apple-darwin.tar.gz"
      sha256 "89834b168c06b75640dd7f21ec56458753d28c35394280b92db4f03018105d26"
    end
  end

  on_linux do
    if Hardware::CPU.arm?
      url "https://github.com/david-engelmann/onrecord/releases/download/v0.1.0/onrecord-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "e0beeeebee9b0f40344f3b51061c8cc089a9c8691447475eb76e809c9de49031"
    else
      url "https://github.com/david-engelmann/onrecord/releases/download/v0.1.0/onrecord-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "5f6c48d929c5c1707dccf4d1f10e66e4dfbea028d429941b8f8238fb52077f55"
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
