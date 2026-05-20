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

## API Key 配置

本项目通过智谱 Coding Plan 的 API Key 查询额度，不需要复制浏览器 Cookie。

打开桌面应用后，点击右上角设置按钮，填写智谱 API Key 并保存。保存后应用会调用：

```text
https://open.bigmodel.cn/api/monitor/usage/quota/limit
```

当前卡片展示：

- 每 5 小时 Token 额度
- 每周 Token 额度
- MCP 每月额度

## 打开方式

### 方式一：Tauri 桌面应用（推荐）

适合以真实桌面悬浮窗口方式运行，也是本项目的推荐打开方式。

```bash
cd D:\aiproject\coding-plan-card
npm install
npm run tauri dev
```

### 方式二：本地网页预览

适合调试前端布局。由于浏览器中没有 Tauri 桌面运行时，涉及 Tauri `invoke` 的功能需要在桌面应用模式下验证。

```bash
cd D:\aiproject\coding-plan-card
npm install
npm run dev
```

启动成功后，在浏览器打开：

```text
http://localhost:1420
```

### 方式三：构建后打开

```bash
cd D:\aiproject\coding-plan-card
npm run tauri build
```

构建完成后，在 `src-tauri/target/release/bundle/` 目录中找到生成的安装包或可执行文件并打开。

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
