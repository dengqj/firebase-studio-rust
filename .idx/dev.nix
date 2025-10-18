# .idx/dev.nix
{ pkgs, ... }: {
  channel = "unstable";

  # 1. 我们只安装需要的核心工具
  # direnv 会被Firebase Studio自动识别并激活
  packages = [
    pkgs.nixVersions.stable
    pkgs.direnv
  ];

  # 2. 移除所有不正确的'idx.direnv'或'idx.config'配置

  # 3. 生命周期钩子保持不变
  idx.workspace = {
    onCreate = {
      # 这个命令现在会在一个具备Flake能力的环境中运行
      warm-up-cache = "nix build .#default";
    };
    onStart = {
      # Wrap the command in nix develop to ensure it runs in the flake environment
      dev-server = "nix develop -c cargo watch -x run";
    };
  };
}