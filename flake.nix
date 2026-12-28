{
  description = "TomOS Windows Mode native libvirt VM manager";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      packages = forAllSystems (system:
        let pkgs = import nixpkgs { inherit system; };
        in {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "tomos-winmode";
            version = "0.2.0";
            src = self;
            cargoLock.lockFile = ./Cargo.lock;
            cargoBuildFlags = [ "-p" "winmode-cli" ];
            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = [ pkgs.libvirt ];
            meta = with pkgs.lib; {
              description = "TomOS Windows Mode native libvirt VM manager";
              homepage = "https://github.com/Spruhantom/Tomos-windowsmode";
              license = licenses.gpl3Plus;
              platforms = [ "x86_64-linux" ];
            };
          };
        });
      devShells = forAllSystems (system:
        let pkgs = import nixpkgs { inherit system; };
        in { default = pkgs.mkShell { packages = with pkgs; [ rustc cargo rustfmt clippy pkg-config libvirt ]; }; });
    };
}
