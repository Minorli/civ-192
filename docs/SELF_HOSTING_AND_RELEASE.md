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

## 02 · 家宽自建服实战：纯 Lucky 七层 HTTPS/WSS 反代安全架构（首选推荐）

在家庭宽带（拥有公网 IPv4 或 IPv6、通过 DDNS 绑定自有域名）环境下部署测试服时，直接在路由器上配置裸四层端口映射（DNAT）会将内网宿主机端口直接暴露给全网自动化 IP 扫描器。

针对 `civ-192` 的单端口二进制 WebSocket 架构，**不开启任何裸端口映射、100% 走纯 Lucky（`gdy666/lucky`）七层 HTTPS/WSS 反向代理** 是兼顾安全性、隐蔽性与近零延迟损耗（内网转发开销 < 0.3 ms）的工程首选方案：

1. **SNI 域名隐身与证书私钥隔离（防公网全端口扫描）**：在 Lucky 中启用 **“未匹配域名直接关闭连接”** 后，全网针对 `公网IP:端口` 的盲扫爬虫因无法提供正确的子域名 SNI，连 TLS 握手都无法完成，内网 `civ192-server` 容器在公网层面实现完全隐身；同时泛域名证书私钥仅留存于 Lucky 进程，与游戏容器彻底隔离。
2. **零额外配置原生透传二进制 WebSocket**：Lucky 的七层 Web 反向代理内置对 `ws://` 与 `wss://` 协议升级头（`Upgrade` / `Connection`）的自动识别与全双工内存管道透传，无需手动编写复杂的反代指令。
3. **单高位端口突破 80/443 封锁**：家用宽带通常封锁 TCP 80 与 443 端口。通过 Lucky 仅监听现有的**单一高位 HTTPS 端口**（例如 `:16666`），即可利用 TLS SNI 域名路由将 `https://civ192.example.com:16666` 精准转发至内网 `127.0.0.1:9192`，无需为游戏额外新开任何路由器防火墙端口。
4. **解锁浏览器 WebGPU 安全上下文（`Secure Context`）**：现代浏览器安全策略强制限制 `navigator.gpu`（WebGPU API）仅在 `https://`（或 `localhost`）安全上下文中暴露。经 Lucky 终结 HTTPS/WSS TLS 后，同一域名既能让浏览器合规启动 WebGPU 渲染 `GET /`，也能为 Windows/macOS Godot 4 原生客户端提供加密 `wss://civ192.example.com:16666/ws` 接入点。
5. **15 秒双向应用层心跳保活**：`civ-192` 协议层内置每 **15 秒**一次的双向 `Ping / Pong` 心跳帧，确保跨代挂机观星与长时演算期间连接始终活跃，不被反代或 NAT 网关静默断链。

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
| **未匹配域名防护** | 开启 **未匹配域名关闭连接 / 静默丢弃** | 阻断公网 IP+端口盲扫爬虫，隐藏内网游戏容器指纹 |
| **原生长连接地址** | `wss://civ192.example.com:16666/ws` | 在 Godot 4 客户端连接面板填入完整 `wss://` 地址与端口号 |

> **补充说明（局域网 / 专网直连场景）**：若在纯内网联调或已配置 WireGuard / Tailscale 组网的受信任环境内，客户端亦可直接连接 `ws://<内网IP>:9192/ws`；公网暴露场景一律推荐使用上述纯 Lucky TLS/SNI 反向代理模式，避免配置裸四层端口映射。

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
| **发行元数据清单** | 全平台通用 | `release-manifest.json` / `SHA256SUMS.txt` | CI 在发布阶段自动汇总全量资产大小、`protocol_version`、最低兼容客户端版本与 SHA-256 校验摘要，作为零限流静态 CDN 资产随 Release 同步发布 |

---

## 05 · 客户端双通道在线更新与 SHA-256 零信任校验

为兼顾公网私服玩家、国内家庭宽带用户以及离线归档校验场景，《第 192 号文明》按终端形态区分更新模型：

### 1. 网页观星端（`client-observatory`）：服务端内嵌零操作热更新

`client-observatory`（WebGPU 观星终端与碑林档案馆）的构建产物直接内嵌编译于 `civ192-server` 单二进制文件与 OCI 容器镜像内。当管理员升级并重启服务端后，浏览器刷新 `https://<domain>:<port>/` 即可无感加载最新前端静态包与着色器管线，无需执行任何客户端安装或版本检测动作。

### 2. 原生桌面端（`client-native`）：游戏服优先、GitHub 回退（Server-First -> GitHub-Fallback）更新路由

已安装的 Windows（`x86_64`）与 macOS（Universal）Godot 4 原生客户端采用**两级更新下载路由策略**。客户端每次成功连接游戏服时，会将目标地址持久化至本地 `user://client_prefs.cfg`（`[network] last_connected_server_url`），后续启动调用 `check_for_updates("")` 时自动读取该记录：

```text
+------------------------------------------------------------------------+
| civ192-client (Windows x86_64 / macOS Universal)                       |
| 启动时读取 user://client_prefs.cfg 中的 last_connected_server_url       |
+------------------------------------------------------------------------+
         |                                           |
         | 第一优先: 已连接过游戏服且托管本地包         | 第二回退: 首次安装未连服 / 服主未放包 /
         | (经 Lucky HTTPS 单端口直下，零 GitHub 依赖) | 游戏服不可达或 /updates/ 返回 404
         v                                           v
+---------------------------------+   +----------------------------------+
| GET /api/version (via Lucky TLS)|   | releases/latest/download/        |
|  - protocol_version             |   |   release-manifest.json          |
|  - min_compatible_client_version|   |  (404 时回退至 GitHub REST API)   |
|  - local_updates_hosted: true   |   +----------------------------------+
|  - release_manifest_url:        |                  |
|      "/updates/release-manifest |                  | 下载 GitHub Release
|       .json" (相对路径自动拼接)  |                  | .zip / .dmg (可选镜像前缀)
+---------------------------------+                  |
         |                                           |
         | GET /updates/release-manifest.json        |
         | & GET /updates/<archive>                  |
         +---------------------+---------------------+
                               v
          +----------------------------------------+
          | 本地分块 SHA-256 零信任校验             |
          | HashingContext 对照 manifest /         |
          | SHA256SUMS.txt 逐块比对完整摘要         |
          +----------------------------------------+
                    |                    |
                  一致                  不一致
                    v                    v
        进入暂存目录并提示应用更新    立即丢弃下载包并阻断替换
```

| 路由层级 | 触发条件与请求端点 | 核心职责与工程优势 |
| :--- | :--- | :--- |
| **一级路由（游戏服直下 · Server-First）** | **已连接过游戏服**，且服主将发行包放入 `./data/updates/`（容器内 `CIV192_UPDATES_DIR=/var/lib/civ192/updates`）；客户端先请求 `GET https://<server>/api/version`，确认 `local_updates_hosted == true`（或返回相对路径 `/updates/release-manifest.json`）后，直接对游戏服 origin 解析相对地址并拉取 `GET /updates/release-manifest.json` 与 `GET /updates/<archive>` | 经 Lucky 单端口 HTTPS 反代满速直下，**完全不依赖 GitHub 连通性**；同时校验 `protocol_version` 与 `min_compatible_client_version`，在建立 `/ws` 二进制长连接前拦截跨协议版本误连 |
| **二级路由（GitHub CDN 回退 · GitHub-Fallback）** | **首次安装尚未连服**（`user://client_prefs.cfg` 无记录）、目标游戏服不可达，或轻量化私服未放置本地 `./data/updates/` 包（`local_updates_hosted == false` 或 `/updates/...` 返回 `404` / 异常）；自动切换至 `https://github.com/Minorli/civ-192/releases/latest/download/release-manifest.json` | 走 GitHub Releases 永久静态重定向地址，彻底规避 `api.github.com` 对未认证公网 IP 的 **60 次/小时** 速率限制；仅当静态清单返回 `404` 时，才降级回退至 GitHub REST API 查询最新版本 |

### 3. 本地分块 SHA-256 零信任校验

无论下载包来自游戏服本地 `/updates/` 目录、官方 GitHub Releases CDN，还是服务端通过 `CIV192_UPDATE_MIRROR_PREFIX` 指定的对象存储/加速镜像前缀，原生客户端均执行完全一致的**零信任校验**：

1. **流式分块摘要计算**：下载完成后，客户端调用 Godot 原生 `HashingContext`（`HASH_SHA256`）对本地压缩包 / `.dmg` 执行固定块大小（64 KB chunked）流式读取与 SHA-256 哈希计算，避免整包载入内存造成峰值占用。
2. **双源摘要强核对**：计算得到的十六进制摘要必须与 `release-manifest.json` 中对应平台条目（`assets.<platform>.sha256`）或同批次 `SHA256SUMS.txt` 完全一致（大小写归一化后逐字符比对）。
3. **失败即丢弃（Fail-Closed）**：若摘要不匹配、文件被截断或清单解析失败，客户端立即删除临时下载文件，拒绝进入暂存与覆盖流程，并向用户输出明确的完整性校验告警。

### 4. `release-manifest.json` 字段契约

CI 在每次标签发布时自动生成的静态清单结构如下；当服主将该清单与安装包一并放入 `./data/updates/` 时，可将 `assets.<platform>.url` 写为相对路径（如 `"/updates/civ192-client-windows-x86_64.zip"`），客户端会自动基于清单所在游戏服的 HTTP/HTTPS origin 拼接完整下载地址：

```json
{
  "tag": "v0.1.0",
  "version": "0.1.0",
  "protocol_version": 1,
  "min_compatible_client_version": "0.1.0",
  "published_at": "2026-12-31T00:00:00Z",
  "repository": "https://github.com/Minorli/civ-192",
  "assets": {
    "windows-x86_64": {
      "filename": "civ192-client-windows-x86_64.zip",
      "url": "https://github.com/Minorli/civ-192/releases/download/v0.1.0/civ192-client-windows-x86_64.zip",
      "sha256": "<64-char-hex>",
      "size_bytes": 123456
    }
  }
}
```

> **家宽服主上行带宽权衡**：
> - **小规模熟人社群（数人至数十人）**：可将 `release-manifest.json` 与对应平台 `.zip` / `.dmg` 直接放入 `./data/updates/`（挂载为容器内 `CIV192_UPDATES_DIR=/var/lib/civ192/updates`），玩家经 Lucky HTTPS 单端口直下，彻底摆脱对 GitHub 连通性的依赖；
> - **大规模百人以上公网服**：建议将 `./data/updates/` 留空（自动分流至 GitHub Releases CDN，零家宽上行开销），或在 `docker-compose.yml` 的 `environment` 中配置 `CIV192_UPDATE_MIRROR_PREFIX` 指向只读对象存储或受信任镜像前缀。由于客户端始终强制执行本地 SHA-256 校验，任何加速节点或中转服都无法篡改分发产物。
