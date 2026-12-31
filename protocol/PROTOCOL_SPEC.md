# 通信协议规范：Binary WebSocket、天道物理黑盒与双向控制信道

> 本文档定义 `civ192-server` 与双端客户端（`client-native` / `client-observatory`）之间的线上二进制通信契约、反作弊物理投影边界以及双向政令与保活机制。

---

## 01 · 传输层与帧格式契约

- **连接端点**：统一复用服务端 HTTP 端口的 `GET /ws` 路径，经标准 HTTP/1.1 `Upgrade: websocket`（生产环境强制 `wss://` over TLS）升级为全双工二进制信道。
- **二进制载荷编码**：所有业务帧均采用 WebSocket Binary Frame（Opcode `0x02`）承载，严禁在实时遥测信道传输冗余 JSON 文本。载荷支持 `Protobuf`（强 Schema 跨语言代码生成）或紧凑自描述 `MessagePack`（用于快速原型期校验），并在握手阶段协商协议版本号 `protocol_version`。
- **双端同源复用**：`client-native`（Godot 4 原生端）与 `client-observatory`（浏览器 WebGPU 观星端）连接同一 `/ws` 端点。服务端依据客户端在握手后发送的 `ClientHello.role` 区分其权限视图：`SETTLEMENT_OPERATOR` 可下发政令并接收聚落微观状态；`OBSERVATORY_WATCHER` 仅订阅只读天道光学遥测与编年史广播。

---

## 02 · 天道物理黑盒原则（Fog of Astrophysics）

为了从协议根源彻底杜绝客户端内存抓包、逆向解析与外部高精度积分器作弊，**《第 192 号文明》在服务端与客户端之间设立不可逾越的物理信息隔离边界**：

1. **禁止下发的绝对天道真值**：由 512-bit CNS / IAS15 积分器维护的恒星与行星质心坐标 $(x, y, z)$、三维速度矢量 $(v_x, v_y, v_z)$、精确质量 $m_i$、李雅普诺夫局部指数及下一帧积分步长，**永不离开 `civ192-server` 内存空间**，亦不以任何形式序列化进入网络数据包。
2. **仅下发地表可观测光学与热力学投影**：服务端按 **5–10 Hz** 频率将 512-bit 天道状态实时投影至行星当前自转系与聚落地理经纬度，生成单向下行帧 `SkyObservationSnapshot`：

```text
SkyObservationSnapshot {
    epoch_id: u64,                  // 当前文明纪元序号，创世白板起步为 0 (Civ #000)
    server_tick: u64,               // 服务端权威逻辑刻
    sim_time_years: f64,            // 宇宙累计演化基准年（展示与编年史索引）
    surface_radiative_flux_wm2: f32,// 当前聚落局地太阳辐射总通量 (W/m^2)
    surface_temp_kelvin: f32,       // 地表环境等效热力学温度 (K)
    effective_gravity_vec: [f32; 3],// 叠加恒星潮汐张量与行星自转离心力后的局地等效重力矢量 (m/s^2)
    stars: [StellarOpticalBody; 3], // 三颗太阳的地面可见光学投影（最多 3 个条目）
}

StellarOpticalBody {
    star_index: u8,                 // 恒星标识符 (0..2)，不暴露真实质量排序
    azimuth_rad: f32,               // 聚落天球坐标系方位角 [0, 2*pi)
    elevation_rad: f32,             // 聚落天球坐标系仰角 [-pi/2, pi/2]（负值表示位于地平线下）
    angular_diameter_rad: f32,      // 视直径（弧度）；远遁时坍缩为点光源，迫近时张开为覆盖地平线的巨日盘
    apparent_magnitude: f32,        // 视星等（决定昼夜天光亮度与星体光晕强度）
    polarization_state: enum {      // 大气偏振光学状态（核心玩法判据）
        SOLAR_CORONA = 0,           // 日冕/太阳态：近距离或正对光源呈现连续圆盘与大气偏振晕
        FLYING_STAR  = 1,           // 飞星态：远距点光源，在大气高层折射下呈现星芒闪烁
    },
    transverse_angular_vel: f32,    // 天球切向角速度 omega_t (rad/s)，用于判定“飞星不动”危险临界态
}
```

客户端（无论是 Godot 4 还是 WebGPU）仅凭 `SkyObservationSnapshot` 驱动大气瑞利散射 Shader、动态平行光阴影方位与温度计读数。玩家若想预测恒/乱纪元拐点，必须在游戏世界内通过观星台测量历元序列并提交给人类/人列计算机求解——而非在网络层窃取天体三维轨道。

---

## 03 · 客户端上行指令集（Client-to-Server Commands）

所有由玩家发起的状态变更请求均通过二进制上行帧 `ClientCommand` 提交，附带单调递增的 `client_seq: u64` 与幂等校验标识，由服务端按当前纪元与物理约束裁决后广播 `CommandAck` 或权威状态增量：

| 指令类别 | 消息标识 | 核心字段 | 服务端权威校验与效应 |
| :--- | :--- | :--- | :--- |
| **生存政令：脱水折叠** | `DEHYDRATE` | `settlement_id`, `population_ratio` | 校验干仓剩余容量与十分钟脱水窗口；成功后将对应比例人口转化为干仓皮卷实体，降低粮水消耗但暴露于自燃风险 |
| **生存政令：浸泡复苏** | `REHYDRATE` | `settlement_id`, `vault_batch_id` | 校验湖泊/蓄水池液态水存量与环境温度区间（严寒封冻期拒绝浸泡）；成功后释放人口恢复劳动力与研究产出 |
| **跨代遗产：石碑铭文抢刻** | `ENGRAVE_MONOLITH` | `stratum_tier`, `inscription_payload`, `coords` | 校验聚落当前材料工艺与剩余生存时间；将本代历法参数、天象警告或哲学遗言刻入深层地壳碑林表，跨 `Epoch Wipe` 持久保留 |
| **人列计算机：门电路提交** | `COMMIT_CIRCUIT` | `formation_id`, `gate_netlist_blob`, `register_width` | 将玩家编排的百万级旗手门电路网表（与/或/非门及全加器拓扑）提交至服务端 `epoch-engine`；校验逻辑完备性后运行有限精度（如 16-bit/32-bit 定点）轨道推演 |
| **链路保活：双向心跳** | `HEARTBEAT` | `client_timestamp_ms`, `echo_nonce` | 每 **15 秒** 由客户端主动发起（或响应服务端 `Ping`），服务端立即回传 `HEARTBEAT_ACK`（`Pong`）并附带往返时延（RTT）估算，防止反代网关与家用 NAT 静默回收连接 |

---

## 04 · 断线重连与纪元代际跳转语义

当客户端短暂断线并重新连接 `/ws` 时，若服务端在其离线期间已经历 `Epoch Wipe`，`SkyObservationSnapshot.epoch_id` 将大于客户端本地缓存值。此时客户端应清空易失性的本代聚落表现层缓存，向服务端请求最新 `GET /api/chronicle` 与新纪元初始地貌快照，在无感重连后直接置身于已经演化数代后的全新文明现场。
