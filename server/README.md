# `server/` — Rust 权威服务端与 512-bit 天道引擎

本目录承载《第 192 号文明》（`civ-192`）的无头（Headless）权威服务端 `civ192-server`，负责驱动唯一确定性混沌宇宙、裁决跨纪元生存状态机、维护三层共享遗产库，并通过单端口（默认 `:9192`）向双端客户端提供 HTTP 静态观星页面与二进制 WebSocket 同步服务。

## 模块 Crate 规划

| Crate 名称 | 核心职责与技术选型 |
| :--- | :--- |
| **`physics-cns512`** | 基于 `rug` / MPFR 的 256–512 bit 任意精度四体（3 恒星 + 1 有质量行星）混沌积分核心，借鉴计算天体力学 CNS 干净数值模拟与 15 阶自适应积分器（IAS15），耦合硬件量子熵源与地表反照率/微冲量蝴蝶效应反馈；严格遵循天道物理黑盒原则，仅向外投射 `SkyObservationSnapshot` |
| **`epoch-engine`** | 恒/乱纪元状态判定与生存治理核心，覆盖六大灭世天象阈值（潮汐张量、洛希极限、大气液化温度）、聚落脱水/浸泡十分钟生死窗口、时间压缩倍率调度、多大陆异步并行编号及人列计算机有限精度网表执行器 |
| **`heritage-vault`** | 基于 SQLite 的持久化层（`universe.db`），管理三层跨代共享遗产（地壳物理遗迹、深层石碑铭文风化与继承、技术记忆解锁）及编年史归档；提供 `civ192-server admin reset` CLI（支持 `--hard` 归零至 `Civ #000`、`--seed` 赛事种子与 `--keep-relic` 跨赛季遗物） |
| **`net-ws`** | 基于 `tokio` 的单端口 HTTP + Binary WebSocket 多路复用网关，统一提供 `GET /`（内嵌 `client-observatory` 静态资源）、`GET /api/status`、`GET /api/chronicle` 与 `GET /ws` 5–10 Hz 遥测广播及 15 秒双向 `Ping / Pong` 心跳保活 |

## 目录结构（规划）

```text
server/
|-- Cargo.toml              # Rust Workspace 配置
`-- crates/
    |-- physics-cns512/     # 512-bit 混沌天体力学积分器
    |-- epoch-engine/       # 纪元生存状态机与人列计算机裁决
    |-- heritage-vault/     # SQLite 三层遗产库与 admin reset CLI
    `-- net-ws/             # 单端口 :9192 HTTP/WSS 权威服务入口
```

## 工程约束

- **零信任客户端**：所有物理真值、政令合法性与纪元覆灭判定均在服务端唯一权威完成。
- **单二进制与容器原生**：编译产物为无外部运行时依赖的静态二进制文件，直接支撑多架构 Docker 镜像（`ghcr.io/minorli/civ-192-server`）与家宽 Lucky 反向代理部署。
