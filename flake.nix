{
  description = "TomOS Windows Mode Rust manager and KDE Plasma 6 widget";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      packages = forAllSystems (system:
        let pkgs = import nixpkgs { inherit system; };
        in {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "tomos-winmode";
            version = "0.1.0";
            src = self;
            cargoLock.lockFile = ./Cargo.lock;
            nativeBuildInputs = [ pkgs.pkg-config ];
            buildInputs = [ pkgs.libvirt ];
            postInstall = ''
              install -Dm644 packaging/plasma/org.tomos.winmode/metadata.json \
                $out/share/plasma/plasmoids/org.tomos.winmode/metadata.json
              install -Dm644 packaging/plasma/org.tomos.winmode/contents/ui/main.qml \
                $out/share/plasma/plasmoids/org.tomos.winmode/contents/ui/main.qml
            '';
            meta = with pkgs.lib; {
              description = "TomOS Windows Mode manager and Plasma 6 widget";
              homepage = "https://github.com/Spruhantom/Tomos-windowsmode";
              license = licenses.gpl3Plus;
              platforms = platforms.linux;
            };
          };
        });
      devShells = forAllSystems (system:
        let pkgs = import nixpkgs { inherit system; };
        in { default = pkgs.mkShell { packages = with pkgs; [ rustc cargo rustfmt clippy libvirt ]; }; });
    };
}
