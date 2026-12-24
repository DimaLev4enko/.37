{
  description = "Формат .37 і програма ff37";
  # Та сама версія, що в системі ноута, щоб нічого зайвого не качати.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/6f06d204d8f2d8761d9da78778745974a3216381";
  outputs = { self, nixpkgs }:
    let
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
      # Це вікно відкриває під час роботи, у самій програмі їх не видно.
      libs = with pkgs; [ wayland libxkbcommon libGL vulkan-loader libx11 libxcursor libxi libxrandr libxcb ];
    in {
      packages.x86_64-linux.default = pkgs.rustPlatform.buildRustPackage {
        pname = "ff37";
        version = "0.1.0";
        # Лише код: правки документації не змушують збирати все наново.
        src = pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./.cargo ./f37 ./f37-macro ./ff37 ./bless ];
        };
        cargoLock.lockFile = ./Cargo.lock;
        cargoBuildFlags = [ "-p" "ff37" "-p" "f37" ];
        doCheck = false; # тести женуться при розробці
        nativeBuildInputs = with pkgs; [ pkg-config makeWrapper shared-mime-info ];
        buildInputs = [ pkgs.alsa-lib ];
        postInstall = ''
          wrapProgram $out/bin/ff37 \
            --prefix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath libs} \
            --suffix PATH : ${pkgs.lib.makeBinPath [ pkgs.ffmpeg ]}
          sh ff37/desktop.sh $out/share ff37
          ln -s ff37 $out/bin/ffmpeg37 # стара назва
        '';
      };
    };
}
