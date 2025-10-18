# .idx/dev.nix
{ pkgs, ... }: {
  # 我们切换到unstable channel来获取最新的Nix Flakes和direnv
  channel = "unstable";

  # 1. 核心变化：我们只需要安装能够加载Flake环境的工具
  packages = [
    pkgs.nixFlakes  # 启用Flakes功能
    pkgs.direnv     # 自动加载环境的工具
  ];

  # 2. 告诉Firebase Studio启用direnv集成
  idx.config.direnv.enable = true;

  # 3. 自动化钩子保持不变，但现在它们将在Flake环境中运行
  idx.workspace = {
    # 工作区首次创建时，预先构建所有依赖并填充Nix缓存
    onCreate = {
      warm-up-cache = "nix build .#default";
    };
    
    # 工作区启动时，启动热重载服务
    onStart = {
      dev-server = "cargo watch -x run";
    };
  };
}
