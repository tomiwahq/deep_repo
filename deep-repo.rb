class DeepRepo < Formula
  desc "Fast, memory-efficient Rust CLI tool for repository context extraction"
  homepage "https://github.com/tomiwahq/deep_repo"
  url "https://github.com/tomiwahq/deep_repo/archive/v0.1.0.tar.gz"
  sha256 "" # This will be filled in after the first release
  license "MIT"

  on_macos do
    if Hardware::CPU.intel?
      url "https://github.com/tomiwahq/deep_repo/releases/download/v0.1.0/deep-repo-x86_64-apple-darwin.tar.gz"
      sha256 "" # This will be filled in after the first release
    end
    if Hardware::CPU.arm?
      url "https://github.com/tomiwahq/deep_repo/releases/download/v0.1.0/deep-repo-aarch64-apple-darwin.tar.gz"
      sha256 "" # This will be filled in after the first release
    end
  end

  def install
    bin.install "deep_repo"
  end

  test do
    # Test that the binary works
    system "#{bin}/deep_repo", "--help"
  end
end
