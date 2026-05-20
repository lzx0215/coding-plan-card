# Zhipu Coding Plan Card

一个基于 Tauri 2 + TypeScript 构建的桌面悬浮小组件，实时显示智谱 Coding Plan 用量信息。

## 功能

- 悬浮桌面卡片，实时展示额度百分比和进度条
- 支持多个额度指标切换（5h Token / 周 Token / 月 MCP）
- 显示每个额度的重置时间
- API Key 鉴权，无需浏览器 Cookie
- 透明无边框窗口，可拖拽、可置顶
- 每分钟自动刷新

## API Key 配置

打开应用后点击右上角设置按钮，填写智谱 API Key 并保存。应用会通过以下接口查询额度：

```text
GET https://open.bigmodel.cn/api/monitor/usage/quota/limit
Authorization: <你的 API Key>
```

当前卡片展示：

- 每 5 小时 Token 额度
- 每周 Token 额度
- MCP 每月额度

## 安装

### 下载安装包

前往 [Releases](https://github.com/lzx0215/coding-plan-card/releases) 下载最新版本：

- Windows: 下载 `.exe` 安装包或 `.msi`
- macOS / Linux: 暂未提供，请从源码构建

### 从源码构建

**前置条件：**

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://rustup.rs/) 最新稳定版
- Tauri 2 系统依赖：
  - Windows: [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) + [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)
  - macOS: `xcode-select --install`
  - Linux: `sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`

```bash
git clone https://github.com/lzx0215/coding-plan-card.git
cd coding-plan-card
npm install
npm run tauri build
```

构建产物在 `src-tauri/target/release/bundle/` 目录中。

## 开发

```bash
# 安装依赖
npm install

# 开发模式（热重载）
npm run tauri dev

# 前端网页预览（仅布局调试）
npm run dev

# 运行测试
npm run test

# 运行 Rust 测试
cargo test --manifest-path src-tauri/Cargo.toml
```

## 技术栈

- **前端:** TypeScript, Vite, Vitest
- **后端:** Rust, Tauri 2, reqwest
- **构建:** Tauri CLI, NSIS / MSI

## 项目结构

```
src/                    # 前端 TypeScript (Vite)
  main.ts               # 应用入口，渲染卡片和设置面板
  api.ts                # Tauri invoke 封装
  credentials.ts        # 凭据辅助函数
  format.ts             # 格式化工具
  types.ts              # TypeScript 类型定义
src-tauri/              # 后端 Rust (Tauri 2)
  src/
    main.rs             # 应用启动
    lib.rs              # Tauri 命令注册
    commands.rs         # Tauri 命令实现
    credentials.rs      # 凭据存储
    api.rs              # 额度查询客户端
    quota.rs            # 响应解析
```

## License

MIT
