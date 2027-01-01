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
          mesa
        ];

        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
          pkgs.wayland
          pkgs.libxkbcommon
          pkgs.vulkan-loader
          pkgs.libGL
        ];

        # Needed on non-NixOS so wgpu finds Nix's Mesa Vulkan/EGL drivers
        VK_DRIVER_FILES = "${pkgs.mesa}/share/vulkan/icd.d/freedreno_icd.aarch64.json";
        __EGL_VENDOR_LIBRARY_DIRS = "${pkgs.mesa}/share/glvnd/egl_vendor.d";
        LIBGL_DRIVERS_PATH = "${pkgs.mesa}/lib/dri";

        shellHook = ''
          echo "Rust development environment"
          rustc --version
          cargo --version
        '';

        RUST_BACKTRACE = "1";
      };
    };
}
