# For a tap repository named homebrew-tap. Before publishing: set the version in
# the url and the checksum of that file (curl -L <url> | shasum -a 256).
class Opsfetch < Formula
  desc "Neofetch for your system, your repositories and their ops stack"
  homepage "https://github.com/traxxo/opsfetch"
  url "https://github.com/traxxo/opsfetch/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "FILL_IN_AFTER_THE_RELEASE"
  license "MIT"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    (testpath/"main.tf").write "module \"x\" {\n}\n"
    assert_match "\"module_count\": 1", shell_output("#{bin}/opsfetch tf --json")
  end
end
