# `client-native/` — Godot 4.x `Forward+` 原生桌面客户端

本目录承载《第 192 号文明》（`civ-192`）的主力 3A 级桌面客户端工程，采用 **Godot 4.x（`Forward+` Vulkan / Metal 渲染管线）** 结合 **Rust GDExtension** 原生扩展构建，以 100% 纯文本 Git 友好的 `.tscn` / `.tres` / `.gdshader` 资产形态组织，完整协议契约见 [`../protocol/PROTOCOL_SPEC.md`](../protocol/PROTOCOL_SPEC.md)。

## 核心渲染与架构管线

- **Rust GDExtension 通信与前端解算层**：接管 `wss://` 二进制 WebSocket 长连接、15 秒 `Ping / Pong` 心跳维护、5–10 Hz `SkyObservationSnapshot` 插值平滑以及与本地聚落交互指令队列。
- **三恒星动态光照与 SDFGI**：根据服务端下发的三颗太阳实时天球方位仰角、视直径与视星等，动态驱动三组方向光级联阴影（CSM）与有向距离场全局光照（SDFGI），还原双日/三日凌空下的多向交错硬阴影与高温灼烧色调映射。
- **物理大气瑞利散射与偏振 Shader**：依据 `SOLAR_CORONA` 与 `FLYING_STAR` 偏振态切换大气高层散射积分模型，在巨日迫近时呈现铺满天穹的红巨日盘与热浪折射，在三日远遁时精确坍缩为闪烁星芒并配合星野冻雪材质过渡。
- **体积雾、火海与地面热力学表现**：结合 `VolumetricFog` 与表面着色器呈现永冻长夜的液化氮氧降雪、干仓自燃火海及巨型金属单摆的冷峻体量感。
- **GPU Compute Shader 三千万旗手方阵实例化**：利用计算着色器与 `MultiMesh` GPU Instancing 批量驱动超大规模人列计算机方阵的举旗、挥旗、进位信号波传播与逻辑门状态高亮，将门电路运算直接视觉化为大地上的宏观几何矩阵。

## 目录结构（规划）

```text
client-native/
|-- project.godot           # Godot 4 Forward+ 工程配置
|-- gdextension/            # Rust 原生通信与二进制解算扩展
|-- shaders/                # 瑞利散射、飞星偏振、体积雾与 Compute Shader
`-- scenes/                 # 天穹观星台、聚落干仓与旗手阵列场景
```

## 发行导出目标

- **Windows (`x86_64`)**：Vulkan `Forward+` 管线（支持 D3D12 回退），打包为绿色便携压缩包 `civ192-client-windows-x86_64.zip`。
- **macOS Universal (`arm64` + `x86_64`)**：原生 Metal `Forward+` 管线，打包为通用应用程序磁盘映像 `civ192-client-macos-universal.dmg`。
