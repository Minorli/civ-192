# `client-observatory/` — TypeScript + WebGPU 守夜人网页观星终端

本目录承载《第 192 号文明》（`civ-192`）的零安装浏览器副屏与轻量观察客户端。构建产物将被直接内嵌打包进 `civ192-server` 二进制文件并由 `GET /` 同端口分发，玩家与观星者无需下载原生桌面安装包即可实时接入宇宙观测；接入与反代要求详见 [`../docs/SELF_HOSTING_AND_RELEASE.md`](../docs/SELF_HOSTING_AND_RELEASE.md)。

## 核心功能定位

- **WebGPU 实时三体天穹同步渲染**：基于原生 WebGPU API（需运行于 `https://` 或 `localhost` 安全上下文）连接服务端 `GET /ws`，以 `OBSERVATORY_WATCHER` 视角实时渲染三颗太阳的方位仰角、飞星偏振闪烁状态、地表等效热力学温度与光影氛围。
- **现世纪元与天象遥测仪表盘**：实时展示当前服务器纪元编号（`Civ #000..#N`）、恒/乱纪元瞬时状态、视星等、辐射通量与切向角速度（`omega_t`）警示，辅助桌面端守夜人团队进行跨屏值守观测。
- **跨纪元编年史与地壳碑林档案馆**：对接服务端 `GET /api/status` 与 `GET /api/chronicle`，提供可检索的历代文明兴衰时间线、六大灭世灾变复盘记录以及前代文明留存于深层地壳的石碑铭文全景阅览。

## 目录结构（规划）

```text
client-observatory/
|-- package.json            # TypeScript 与前端构建配置
|-- src/
|   |-- net/                # WebSocket 二进制帧解码与 15s 心跳保活
|   |-- webgpu/             # 天穹偏振与恒星轨道视界着色器管线
|   `-- chronicle/          # 纪元状态面板与碑林档案视图
`-- dist/                   # 编译产出静态包（由 civ192-server 内嵌分发）
```

## 构建与集成流

1. 使用 TypeScript 与现代前端打包工具链（`npm run build`）将源码编译为纯静态 `dist/` 资源目录。
2. `civ192-server` 在编译期嵌入 `dist/` 资源目录，并随多架构 Docker 镜像与单二进制产物统一通过 `:9192` 对外服务。
