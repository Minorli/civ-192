# 部署、反代穿透与发行架构：自建宇宙、Lucky 反代与双端打包规范

> 本文档定义《第 192 号文明》（`civ-192`）的网络传输拓扑、家宽反向代理穿透方案、Docker 容器化私服部署、赛季重置（`RESET`）运维命令以及 GitHub Releases 双端自动化分发矩阵。

---

## 01 · 单端口多路复用 C/S 网络拓扑

`civ192-server`（Rust 权威服务端）采用**单端口 HTTP/WebSocket 多路复用架构**，默认仅监听单一 TCP 端口 `:9192`（可通过环境变量 `CIV192_BIND_ADDR` 覆写），在同一端口上统一承载控制面静态资源、只读查询 API 与实时二进制长连接：

| 路由端点 | 协议形态 | 服务对象与职责 |
| :--- | :--- | :--- |
| `GET /` | HTTP 静态分发 | 分发内嵌编译于服务端二进制中的 `client-observatory`（WebGPU 守夜人观星终端与编年史碑林档案馆），实现零额外 Web 容器的开箱即用访问 |
| `GET /api/status` | HTTP JSON | 返回服务器当前纪元编号（`Civ #000..#N`）、在世聚落概况、最近天象状态与在线守夜人计数 |
| `GET /api/chronicle` | HTTP JSON | 返回历代文明编年史摘要、深层地壳碑林铭文索引与已归档赛季历史 |
| `GET /ws` | Binary WebSocket | 升级为全双工二进制帧信道（`Protobuf / MessagePack`），同时服务 **Godot 4 原生桌面客户端（Windows / macOS）** 与 **WebGPU 浏览器观星终端** |

### 为何选择基于 TLS 的二进制 WebSocket（`wss://`）而非裸 UDP

在传统高频动作射击游戏（Twitch FPS）中，低延迟优先于可靠性，通常需要基于裸 UDP（或 QUIC/KCP）设计不可靠信道。但《第 192 号文明》的领域模型决定了 **`WSS`（Binary WebSocket over TLS）在工程可靠性与穿透能力上显著优于裸 UDP**：

1. **物理帧率与指令语义匹配**：本作核心同步负载为 **5–10 Hz 的天道光学遥测快照**（`SkyObservationSnapshot`）以及**绝对零丢包要求**的文明存续政令（脱水/浸泡指令、石碑铭文抢刻、人列计算机逻辑门提交）。TCP 层的有序可靠交付省去了在应用层重复造轮子实现丢包重传与乱序重组状态机的复杂度。
2. **原生消息边界与二进制零文本开销**：WebSocket 在协议帧层天然提供消息边界分帧，载荷直接封装 `Protobuf / MessagePack` 紧凑二进制字节流，兼具低带宽占用与强 Schema 演进能力。
3. **校园网与企业内网穿透友好**：UDP 流量在高校校园网、企业代理及部分运营商跨省链路中常遭遇严格 QoS 限流或策略阻断；而 `wss://` 在网络层表现为标准 HTTPS 443/高位端口 TLS 流，具备最高的防火墙穿透率。
4. **标准七层反代无缝兼容**：所有主流反向代理（Lucky、Nginx、Caddy、Traefik、Cloudflare Tunnel）均原生支持 HTTP/1.1 `Upgrade: websocket` 握手，无需维护额外的 UDP 端口映射表或暴露裸机公网端口。

---

## 02 · 家宽自建服实战：Lucky 七层反代与 OpenWrt 四层端口映射双模式

在家庭宽带（拥有公网 IPv4 或 IPv6、通过 DDNS 绑定自有域名）环境下部署测试服时，`civ192-server` 同时原生支持 **Lucky（`gdy666/lucky`）七层 HTTPS/WSS 反向代理** 与 **OpenWrt 路由器四层端口映射（DNAT / IPv6 转发）** 两种接入方式，服主甚至可同时开启二者实现互补：

### 模式 A：DDNS + Lucky 七层反向代理（兼顾原生客户端与浏览器 WebGPU 的推荐模式）

Lucky 同时内置了四层端口转发与七层 Web 反向代理；针对 `civ-192` 的单端口多路复用架构，使用 **Lucky 的「Web 服务 · 反向代理」** 具备四项突出优势：

1. **零额外配置原生透传 WebSocket**：Lucky 的七层 Web 反向代理内置对 `ws://` 与 `wss://` 协议升级头（`Upgrade` / `Connection`）的自动识别与透传，无需手动编写复杂的 Nginx `proxy_set_header` 指令。
2. **单高位端口复破 80/443 封锁**：家用宽带通常封锁 TCP 80 与 443 端口。通过 Lucky 仅在路由器映射**单一高位 TCP 端口**（例如 `:16666`），即可利用 TLS SNI 域名路由将 `https://civ192.example.com:16666` 精准转发至内网 `127.0.0.1:9192`，并由 Lucky 内置 ACME 客户端自动完成 Let's Encrypt / ZeroSSL 泛域名证书的申请与续签，彻底避免多端口暴露面。
3. **解锁浏览器 WebGPU 安全上下文（`Secure Context`）**：现代浏览器安全策略强制限制 `navigator.gpu`（WebGPU API）仅在 `https://`（或 `localhost`）安全上下文中暴露；若直接通过远程明文 `http://<公网IP>:9192` 访问观星终端，浏览器将直接禁用 WebGPU 渲染管线。经 Lucky 终结 HTTPS/WSS TLS 后，同一地址既能让浏览器合规启动 WebGPU 渲染 `GET /`，也能为 Windows/macOS 原生客户端提供加密 `wss://civ192.example.com:16666/ws` 接入点。
4. **15 秒双向应用层心跳保活**：家宽 NAT 网关与反向代理通常对空闲 TCP 连接设有 60–120 秒的超时回收阈值。`civ-192` 协议层内置每 **15 秒**一次的双向 `Ping / Pong` 心跳帧，确保跨代挂机观星与长时演算期间连接始终处于活跃状态，不被反代静默断链。

### 家宽穿透网络拓扑

```text
+-------------------------------------------------------------------+
| 公网玩家终端                                                      |
|  - Godot 4 原生客户端 (Win/macOS) -> wss://civ192.example.com:16666/ws |
|  - 浏览器 WebGPU 观星终端         -> https://civ192.example.com:16666/   |
+---------------------------------+---------------------------------+
                                  |
                                  | TLS 1.3 (SNI + ACME 自动证书)
                                  v
+-------------------------------------------------------------------+
| 家宽网关 / 软路由 (仅开放单个高位 TCP 端口，如 :16666)              |
|  [ DDNS ]  动态解析公网 IPv4 / IPv6 至 civ192.example.com          |
|  [ Lucky ] Web 服务 · 反向代理 (自动识别 HTTP 与 WebSocket 升级)   |
+---------------------------------+---------------------------------+
                                  |
                                  | 内网明文 HTTP / WS (:9192)
                                  v
+-------------------------------------------------------------------+
| 宿主机 / NAS (Docker Compose)                                     |
|  [ civ192-server:9192 ]                                           |
|    |-- GET /              -> WebGPU Observatory 静态资源           |
|    |-- GET /api/*         -> 纪元状态与编年史 API                  |
|    |-- GET /ws            -> 512-bit 混沌同步 & 政令双向二进制信道  |
|    +-- /var/lib/civ192    -> SQLite 持久化数据卷 (三层共享遗产库)   |
+-------------------------------------------------------------------+
```

### Lucky 配置核对清单

| 配置项 | 推荐设定 | 说明 |
| :--- | :--- | :--- |
| **监听端口** | 单一公网映射高位端口（如 `16666`），启用 **TLS** | 路由器防火墙仅放行此 TCP 端口入站，无需放行 UDP |
| **SSL 证书** | Lucky ACME DNS-01 自动申请并绑定域名 | 避免 HTTP-01 验证依赖 80 端口导致的家宽签发失败 |
| **Web 服务规则类型** | **反向代理**（Layer-7） | 前端域名填 `civ192.example.com`，后端地址填 `http://<宿主机内网IP>:9192` |
| **安全上下文自检** | 浏览器访问 `https://civ192.example.com:16666/` | 地址栏锁标正常且控制台 `navigator.gpu !== undefined` |
| **原生长连接地址** | `wss://civ192.example.com:16666/ws` | 在 Godot 4 客户端连接面板填入完整 `wss://` 地址与端口号 |

### 模式 B：OpenWrt 路由器四层端口映射（原生客户端极简低延迟直连模式）

若家宽主路由运行 **OpenWrt**，服主亦可直接在 OpenWrt「网络 → 防火墙 → 端口转发（Port Forwards）」中添加一条四层 TCP（及预留 QUIC/UDP）DNAT 映射规则（例如将公网 `:19192` 直接映射至内网宿主机 `:9192`）：

- **优势**：数据包由 OpenWrt 内核 `nftables / iptables` 直接完成四层转发，省去用户态反向代理进程的 TLS 加解密开销，路径最短；未来若服务端启用可选的 `QUIC (UDP)` 高频遥测通道，也可在 OpenWrt 中一键放行同端口 UDP 映射。
- **与 Lucky 配合建议（黄金双通道）**：
  - 若仅面向下载了 **Windows / macOS Godot 4 原生客户端** 的测试玩家，OpenWrt 直接映射端口开箱即用（客户端支持 `ws://<DDNS域名>:19192/ws` 或服务端自加载证书后的 `wss://` 直连）；
  - 若同时希望玩家能在微信/浏览器中点开链接体验 **WebGPU 守夜人观星终端**（因浏览器强制要求受信任 CA 签发的 `https://` 证书才开放 `navigator.gpu`），推荐**在 OpenWrt 上将端口映射给内网 Lucky（或由 OpenWrt 本机运行的 Lucky 监听公网端口）统一终结 ACME 自动续期 TLS 证书**，即可同时获得内核级稳定映射与全平台 HTTPS/WSS 兼容。

---

## 03 · 私服容器化部署与 `RESET` 宇宙管理命令

### 容器化一键启停（Docker Compose）

官方提供内嵌 WebGPU 观星终端静态资源的多架构容器镜像 `ghcr.io/minorli/civ-192-server`。私服管理员仅需维护一份 `docker-compose.yml` 与持久化目录 `./data`：

```yaml
services:
  civ192-server:
    image: ghcr.io/minorli/civ-192-server:latest
    container_name: civ192-server
    restart: unless-stopped
    ports:
      - "9192:9192"
    environment:
      - CIV192_BIND_ADDR=0.0.0.0:9192
      - CIV192_DB_PATH=/var/lib/civ192/universe.db
      - CIV192_RUST_LOG=info
    volumes:
      - ./data:/var/lib/civ192
```

启动与日志查看：

```bash
mkdir -p ./data
docker compose up -d
docker compose logs -f civ192-server
```

持久化目录 `./data`（挂载至容器内 `/var/lib/civ192`）存放唯一状态数据库 `universe.db`（包含当前 512-bit 天体状态向量快照、三层共享遗产库、地壳碑林铭文与赛季归档文件）。

### 正常纪元轮回（`Epoch Wipe`）与管理员 `RESET` 的机制边界

运维人员必须严格区分游戏内部自然演进的**纪元覆灭**与管理员触发的**宇宙赛季重置**：

| 维度 | 正常游戏内 `Epoch Wipe`（`Civ #N -> Civ #(N+1)`） | 管理员 CLI `civ192-server admin reset` |
| :--- | :--- | :--- |
| **触发方式** | 行星遭遇永冻长夜、巨日烈焰、大撕裂等六大灭世天象后**自动触发** | 服务端管理员通过 CLI 手动执行，用于开启全新独立赛季 |
| **天体轨道连续性** | **严格保留 512-bit 相空间轨道状态**，三颗太阳与行星按既有动量继续演化 | 重置轨道状态，重新生成或指定初始 512-bit 天体条件 |
| **三层共享遗产库** | **完整保留**：地壳物理遗迹、深层石碑铭文（可被风化）与文明技术记忆按规则继承至下一代 | 清空（或按参数保留历史彩蛋遗物），将文明编号严格归零至 **`Civ #000`** |
| **历史档案处理** | 实时写入当前赛季编年史事件表 | 自动将本赛季完整纪元历史导出归档为 `chronicle-season-K.json` |

### 管理员 `RESET` 命令规范

通过宿主机向运行中的容器下发管理指令（执行硬重置前建议通知在线守夜人）：

```bash
# 1. 标准硬重置：归档当前赛季 chronicle-season-K.json，采集新 512-bit 量子/硬件熵源种子，宇宙归零至 Civ #000 白板状态
docker compose exec civ192-server civ192-server admin reset --hard

# 2. 确定性锦标赛赛季：指定 128 位十六进制（512-bit）种子，使多个独立私服或赛事分服运行完全一致的初始混沌宇宙
docker compose exec civ192-server civ192-server admin reset --hard --seed 9F4A...C108

# 3. 保留跨赛季遗物彩蛋：重置并归档后，将上一赛季的终局总结碑文作为隐蔽地壳遗物掩埋于新宇宙深层地层
docker compose exec civ192-server civ192-server admin reset --hard --keep-relic
```

---

## 04 · GitHub Releases 自动化构建与分发矩阵

每当仓库推送语义化版本标签（`v0.x.0`）时，GitHub Actions CI/CD 流水线将自动交叉编译、打包并发布全套双端独立发行产物，确保普通玩家与私服部署者无需配置 Rust 或 Godot 本地构建工具链即可直接运行：

| 发行模块 | 目标平台与架构 | 产物文件名 / 镜像标签 | 渲染后端与打包说明 |
| :--- | :--- | :--- | :--- |
| **`client-native`** | Windows `x86_64` | `civ192-client-windows-x86_64.zip` | 绿色便携压缩包，内含独立可执行 `.exe`、Godot `Forward+` 导出 `.pck` 及 Rust GDExtension 动态库；默认启用 Vulkan，兼容 D3D12 回退 |
| **`client-native`** | macOS Universal (`arm64` + `x86_64`) | `civ192-client-macos-universal.dmg` | Apple Silicon 与 Intel 双架构通用 `.app` 磁盘映像；基于原生 Metal `Forward+` 管线运行 |
| **`server`** | Linux `x86_64` | `civ192-server-linux-x86_64.tar.gz` | 静态链接无头服务端单二进制文件，内置编译好的 `client-observatory` 静态资源包 |
| **`server`** | Linux `aarch64` | `civ192-server-linux-aarch64.tar.gz` | 面向 ARM64 云主机与树莓派/NAS 节点的静态单二进制文件 |
| **`server`** | macOS Universal | `civ192-server-macos-universal.tar.gz` | Apple Silicon 与 Intel 通用本地测试服务端二进制文件 |
| **`server`** | Windows `x86_64` | `civ192-server-windows-x86_64.zip` | Windows 桌面宿主机本地一键起服二进制压缩包 |
| **`server` 容器镜像** | `linux/amd64`, `linux/arm64` | `ghcr.io/minorli/civ-192-server:<tag>` | 多架构 OCI 容器镜像（同时推送 `latest` 与版本标签），内置 `client-observatory` WebGPU 静态捆绑包，开箱适配 Docker Compose 与 Lucky 反向代理 |
