{ pkgs ? import <nixpkgs> { } }:

let
  chess-analyzer = pkgs.rustPlatform.buildRustPackage {
    pname = "chess-analyzer";
    version = "0.1.0";

    src = ./.;

    cargoLock = {
      lockFile = ./Cargo.lock;
    };

    nativeBuildInputs = with pkgs; [
      pkg-config
    ];

    buildInputs = with pkgs; [
      openssl
    ];

    # Собираем только нужный бинарник (монорепо / workspace)
    cargoBuildFlags = [ "--bin" "chess-analyzer" ];
    cargoTestFlags = [ "--bin" "chess-analyzer" ];
  };

  stockfish = pkgs.stockfish;

in
pkgs.dockerTools.buildLayeredImage {
  name = "chess-analyzer";
  tag = "latest";

  contents = [
    chess-analyzer
    stockfish
    pkgs.cacert
  ];

  config = {
    Cmd = [ "${chess-analyzer}/bin/chess-analyzer" ];
    ExposedPorts = {
      "3000/tcp" = {};
    };
    User = "appuser";
    WorkingDir = "/app";
    Env = [
      # В Nix Stockfish лежит в /nix/store/...-stockfish/bin/stockfish.
      # Передаём путь через переменную, как в Dockerfile.
      "STOCKFISH_PATH=${stockfish}/bin/stockfish"
    ];
  };

  # Создаём /app и непривилегированного пользователя (uid 1000)
  extraCommands = ''
    mkdir -p app
    chown 1000:1000 app
  '';
}
