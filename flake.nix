{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    nixpkgs-unstable.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
  };

  outputs = { nixpkgs, nixpkgs-unstable, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      unstable = import nixpkgs-unstable { inherit system; };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          unstable.dioxus-cli
          unstable.wasm-bindgen-cli_0_2_130
          pkgs.mdbook
          pkgs.pkg-config
          pkgs.openssl
          pkgs.clang
        ];

        OPENSSL_DIR = "${pkgs.openssl.dev}";
        PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
      };
    };
}
