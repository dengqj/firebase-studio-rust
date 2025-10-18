# flake.nix
{
  description = "A flake for a robust Rust development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    crane.url = "github:ipetkov/crane";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, crane, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        
        # 1. 使用crane来构建我们的Rust项目
        craneLibRaw = crane.lib.${system};
        craneLib = craneLibRaw.overrideToolchain (
          pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml
        );

        # 2. 从Cargo.toml和Cargo.lock构建并缓存所有依赖项
        cargoArtifacts = craneLib.buildDepsOnly {
          src = ./.;
        };

        # 3. 构建我们自己的代码，并将其与缓存的依赖项链接起来
        my-app = craneLib.buildPackage {
          src = ./.;
          buildInputs = [ cargoArtifacts ];
        };

      in
      {
        # 'nix build' 将会构建这个包
        packages.default = my-app;

        # 'nix develop' 将会激活这个包含所有工具的开发环境
        devShells.default = pkgs.mkShell {
          # 这是关键：我们把所有开发工具和系统依赖都放在这里
          inputsFrom = [ my-app ];
          
          nativeBuildInputs = with pkgs; [
            # 核心开发工具
            craneLib.cargo # 来自crane的cargo
            craneLib.rustc # 来自crane的rustc
            rust-analyzer # 保证IDE集成
            
            # 开发体验优化工具
            cargo-watch
            
            # 任何需要的系统依赖
            openssl
            pkg-config
          ];

          # 设置环境变量，让rust-analyzer能找到源代码
          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        };
      }
    );
}
