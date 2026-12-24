{
  description = "Rust wgpu development environment";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { self, nixpkgs }:
    let
      system = "aarch64-linux";
      pkgs = import nixpkgs { inherit system; };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          rustc
          cargo
          rustfmt
          clippy
          rust-analyzer

          pkg-config
          gcc

          vulkan-loader
          vulkan-headers
          vulkan-tools

          wayland
          libxkbcommon
          libGL
        ];

        shellHook = ''
          echo "Rust development environment"
          rustc --version
          cargo --version
        '';

        RUST_BACKTRACE = "1";
      };
    };
}
