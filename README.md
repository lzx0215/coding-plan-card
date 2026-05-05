# Zhipu Coding Plan Card

一个基于 Tauri 2 + TypeScript 构建的桌面小组件，用于在桌面悬浮显示智谱 Coding Plan 用量信息。

## 前置条件

在其他电脑上运行此项目前，请确保已安装以下环境：

### 1. Node.js (>= 18)

下载地址：https://nodejs.org/

验证安装：
```bash
node -v
npm -v
```

### 2. Rust (最新稳定版)

通过 rustup 安装：
```bash
# Windows: 下载并运行 https://rustup.rs/
# 或使用 winget:
winget install Rustlang.Rustup

# macOS / Linux:
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

验证安装：
```bash
rustc -v
cargo -v
```

### 3. Tauri 2 系统依赖

**Windows：**
- [Microsoft Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)（安装时勾选 "C++ build tools" 工作负载）
- [WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)（Windows 10/11 已预装）

**macOS：**
- Xcode Command Line Tools：
```bash
xcode-select --install
```

**Linux (Ubuntu/Debian)：**
```bash
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

## 快速开始

```bash
# 克隆项目
git clone https://gitee.com/toosaka0215/coding-plan-card.git
cd coding-plan-card

# 安装前端依赖
npm install

# 开发模式运行
npm run tauri dev

# 构建安装包
npm run tauri build
```

## 测试

```bash
# 运行测试
npm run test

# 监听模式
npm run test:watch
```

## 项目结构

- `src/` — 前端 TypeScript 代码（Vite）
- `src-tauri/` — 后端 Rust 代码（Tauri 2）
- `src-tauri/src/commands.rs` — Tauri 命令（API 调用等）
- `src-tauri/src/credentials.rs` — 凭据管理
