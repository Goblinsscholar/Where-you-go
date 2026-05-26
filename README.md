# Where You Go

一个轻量级桌面全屏覆盖工具，通过全局快捷键即时呼出，以大字体在屏幕上展示文本内容。

适用于任何需要展示文字的场景。

![Screenshot](screenshot.png)

## 功能特性

- **全局快捷键** — 随时随地按 `Ctrl+Shift+Space` 呼出/隐藏覆盖层
- **输入即展示** — 输入文字后按回车，以超大字体全屏显示
- **历史记录** — 方向键 ↑/↓ 快速浏览最近 10 条记录
- **系统托盘** — 托盘图标支持快速切换和开机自启选项
- **单实例运行** — 只允许一个实例运行，重复启动自动显示窗口

## 使用指南

| 操作 | 按键 |
|---|---|
| 切换覆盖层 | `Ctrl+Shift+Space`（全局） |
| 确认文字 / 下一步 | `Enter` |
| 浏览历史 | `↑` / `↓` |
| 隐藏（输入模式） | `Escape` |
| 隐藏（展示模式） | `Escape` 或点击屏幕 |

覆盖层启动后默认处于**输入模式**。输入文字后按回车进入全屏展示，再次按回车或 Escape 返回输入模式。

## 技术栈

| 层 | 技术 |
|---|---|
| 前端 | React 19, TypeScript, Tailwind CSS 4 |
| 构建工具 | Vite 6 |
| 桌面框架 | Tauri 2 (Rust) |
| 插件 | global-shortcut, single-instance, autostart |

## 已发行文件

[在这里](https://github.com/Goblinsscholar/Where-you-go/releases/tag/v0.1.0)

## 开发

```bash
# 安装依赖
npm install

# 启动开发模式
npm run tauri:dev

# 构建生产版本
npm run tauri:build
```

开发服务器运行在 `http://localhost:1420`。开发模式下 Tauri 从此地址加载前端，生产模式则加载预构建的 `dist/` 目录。

## 项目结构

```
src/              React 前端
├── App.tsx       主覆盖层组件
├── main.tsx      入口文件
└── styles/       全局样式 (Tailwind)

src-tauri/        Tauri 后端 (Rust)
├── src/
│   ├── main.rs      二进制入口
│   ├── lib.rs       应用初始化和插件
│   ├── window.rs    覆盖层窗口管理
│   ├── shortcuts.rs 全局快捷键注册
│   └── tray.rs      系统托盘和菜单
└── tauri.conf.json  Tauri 配置
```
## 关于本项目

Where you go 是一个 **Vibe Coding** 项目。

本项目的全部代码均通过 **Claude Code** 辅助开发完成。

Vibe Coding 是一种新兴的开发范式：开发者用自然语言描述需求和架构方向，AI 生成具体的代码实现。这种方式极大加速了从想法到产品的转化过程，使得个人开发者也能快速构建高质量的桌面应用。

源码完全开放，欢迎参考和贡献。

