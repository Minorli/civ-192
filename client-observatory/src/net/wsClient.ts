import {
  type ClientFrame,
  type ClientRole,
  type CommandPayload,
  HEARTBEAT_INTERVAL_MS,
  PROTOCOL_VERSION_V1,
  type ServerFrame,
  decodeServerFrame,
  encodeClientFrame,
} from './protocol.ts';

export type ConnectionState = 'CONNECTING' | 'CONNECTED' | 'RECONNECTING' | 'OFFLINE';

export interface WsClientCallbacks {
  onStateChange: (state: ConnectionState, attempt: number, detail: string) => void;
  onFrame: (frame: ServerFrame) => void;
  onRttUpdate: (rttMs: number) => void;
  onEpochJump: (previousEpochId: number, newEpochId: number) => void;
}

export interface WsConnectOptions {
  role: ClientRole;
  playerHandle: string | null;
  settlementId: string;
}

const MAX_BACKOFF_MS = 16_000;
const BASE_BACKOFF_MS = 1_000;

/**
 * Resolves the single-port binary WebSocket endpoint (`wss://` on HTTPS / Lucky TLS proxy,
 * `ws://` on plain HTTP LAN / local dev).
 */
export function resolveWebSocketUrl(): string {
  const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  return `${proto}//${window.location.host}/ws`;
}

function generateIdempotencyKey(seq: number): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return `${seq}-${crypto.randomUUID()}`;
  }
  return `${seq}-${Date.now()}-${Math.random().toString(16).slice(2, 10)}`;
}

/**
 * Resilient binary MessagePack WebSocket client implementing:
 * - Automatic `CLIENT_HELLO` handshake
 * - Mandatory 15-second `HEARTBEAT` / `HEARTBEAT_ACK` keepalive with live RTT measurement
 * - Exponential backoff reconnection
 * - Epoch-jump detection across `Epoch Wipe` events
 */
export class ObservatoryWsClient {
  private ws: WebSocket | null = null;
  private heartbeatTimer: number | null = null;
  private reconnectTimer: number | null = null;
  private reconnectAttempt = 0;
  private manualClosed = false;
  private clientSeq = 1;
  private heartbeatNonce = 1;
  private pendingHeartbeats = new Map<number, number>();
  private lastKnownEpochId: number | null = null;
  private heartbeatIntervalMs = HEARTBEAT_INTERVAL_MS;
  private options: WsConnectOptions;
  private readonly callbacks: WsClientCallbacks;

  constructor(options: WsConnectOptions, callbacks: WsClientCallbacks) {
    this.options = { ...options };
    this.callbacks = callbacks;
  }

  public get url(): string {
    return resolveWebSocketUrl();
  }

  public connect(): void {
    this.manualClosed = false;
    this.clearReconnectTimer();
    this.openSocket();
  }

  public disconnect(): void {
    this.manualClosed = true;
    this.clearHeartbeatTimer();
    this.clearReconnectTimer();
    if (this.ws) {
      this.ws.onopen = null;
      this.ws.onmessage = null;
      this.ws.onerror = null;
      this.ws.onclose = null;
      this.ws.close(1000, 'Client switching session');
      this.ws = null;
    }
    this.pendingHeartbeats.clear();
    this.callbacks.onStateChange('OFFLINE', 0, 'Disconnected');
  }

  public updateOptions(next: Partial<WsConnectOptions>, reconnectNow = false): void {
    this.options = { ...this.options, ...next };
    if (reconnectNow) {
      this.disconnect();
      this.reconnectAttempt = 0;
      this.connect();
    } else if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      this.sendHello();
    }
  }

  public sendCommand(payload: CommandPayload): number | null {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      return null;
    }
    const seq = this.clientSeq++;
    const frame: ClientFrame = {
      type: 'CLIENT_COMMAND',
      client_seq: seq,
      idempotency_key: generateIdempotencyKey(seq),
      payload,
    };
    this.sendFrame(frame);
    return seq;
  }

  public getLastKnownEpochId(): number | null {
    return this.lastKnownEpochId;
  }

  private openSocket(): void {
    if (this.ws) {
      this.ws.onclose = null;
      this.ws.close();
      this.ws = null;
    }

    const endpoint = this.url;
    const isRetry = this.reconnectAttempt > 0;
    this.callbacks.onStateChange(
      isRetry ? 'RECONNECTING' : 'CONNECTING',
      this.reconnectAttempt,
      endpoint,
    );

    let socket: WebSocket;
    try {
      socket = new WebSocket(endpoint);
    } catch {
      this.scheduleReconnect('WebSocket construction failed');
      return;
    }

    socket.binaryType = 'arraybuffer';
    this.ws = socket;

    socket.onopen = () => {
      this.reconnectAttempt = 0;
      this.callbacks.onStateChange('CONNECTED', 0, endpoint);
      this.sendHello();
      this.sendHeartbeat();
      this.startHeartbeatLoop();
    };

    socket.onmessage = (event: MessageEvent) => {
      if (!(event.data instanceof ArrayBuffer)) {
        return;
      }
      let frame: ServerFrame | null = null;
      try {
        frame = decodeServerFrame(event.data);
      } catch {
        return;
      }
      if (!frame) return;

      if (frame.type === 'SERVER_WELCOME') {
        const serverInterval = Math.max(5, frame.heartbeat_interval_secs) * 1000;
        if (serverInterval !== this.heartbeatIntervalMs) {
          this.heartbeatIntervalMs = serverInterval;
          this.startHeartbeatLoop();
        }
        this.checkEpochJump(frame.epoch_id, frame.epoch_wiped_since_client);
      } else if (frame.type === 'SKY_OBSERVATION') {
        this.checkEpochJump(frame.epoch_id, false);
      } else if (frame.type === 'HEARTBEAT_ACK') {
        const sentAt = this.pendingHeartbeats.get(frame.echo_nonce);
        if (sentAt !== undefined) {
          this.pendingHeartbeats.delete(frame.echo_nonce);
          const rtt = Math.max(0, Math.round(performance.now() - sentAt));
          this.callbacks.onRttUpdate(rtt);
        } else {
          const fallbackRtt = Math.max(0, Math.round(Date.now() - frame.client_timestamp_ms));
          this.callbacks.onRttUpdate(fallbackRtt);
        }
      }

      this.callbacks.onFrame(frame);
    };

    socket.onerror = () => {
      // onclose handles state transition and backoff scheduling.
    };

    socket.onclose = (ev: CloseEvent) => {
      this.clearHeartbeatTimer();
      this.pendingHeartbeats.clear();
      this.ws = null;
      if (!this.manualClosed) {
        const reason = ev.reason || `code ${ev.code}`;
        this.scheduleReconnect(reason);
      }
    };
  }

  private checkEpochJump(incomingEpochId: number, serverReportedWipe: boolean): void {
    const previous = this.lastKnownEpochId;
    this.lastKnownEpochId = incomingEpochId;
    if (previous !== null && incomingEpochId !== previous) {
      this.callbacks.onEpochJump(previous, incomingEpochId);
    } else if (serverReportedWipe && previous !== null) {
      this.callbacks.onEpochJump(previous, incomingEpochId);
    }
  }

  private sendHello(): void {
    const frame: ClientFrame = {
      type: 'CLIENT_HELLO',
      protocol_version: PROTOCOL_VERSION_V1,
      role: this.options.role,
      player_handle: this.options.playerHandle,
      settlement_id: this.options.settlementId,
      last_known_epoch_id: this.lastKnownEpochId,
    };
    this.sendFrame(frame);
  }

  private sendHeartbeat(): void {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) return;
    const nonce = this.heartbeatNonce++;
    this.pendingHeartbeats.set(nonce, performance.now());
    if (this.pendingHeartbeats.size > 16) {
      const oldest = this.pendingHeartbeats.keys().next().value;
      if (oldest !== undefined) this.pendingHeartbeats.delete(oldest);
    }
    this.sendFrame({
      type: 'HEARTBEAT',
      client_timestamp_ms: Date.now(),
      echo_nonce: nonce,
    });
  }

  private sendFrame(frame: ClientFrame): void {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) return;
    const encoded = encodeClientFrame(frame);
    this.ws.send(encoded);
  }

  private startHeartbeatLoop(): void {
    this.clearHeartbeatTimer();
    this.heartbeatTimer = window.setInterval(() => {
      this.sendHeartbeat();
    }, this.heartbeatIntervalMs);
  }

  private clearHeartbeatTimer(): void {
    if (this.heartbeatTimer !== null) {
      window.clearInterval(this.heartbeatTimer);
      this.heartbeatTimer = null;
    }
  }

  private scheduleReconnect(reason: string): void {
    this.clearReconnectTimer();
    this.reconnectAttempt += 1;
    const exp = Math.min(this.reconnectAttempt - 1, 5);
    const delay = Math.min(MAX_BACKOFF_MS, BASE_BACKOFF_MS * Math.pow(2, exp));
    this.callbacks.onStateChange(
      'RECONNECTING',
      this.reconnectAttempt,
      `Retry in ${(delay / 1000).toFixed(0)}s (${reason})`,
    );
    this.reconnectTimer = window.setTimeout(() => {
      this.openSocket();
    }, delay);
  }

  private clearReconnectTimer(): void {
    if (this.reconnectTimer !== null) {
      window.clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
  }
}
