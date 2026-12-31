/**
 * Civilization No. 192 (civ-192) — 卷陆 · 大秦「秦一号」三千万玄甲旗阵推演案
 *
 * Strictly follows Chapter 18 Von Neumann human-formation specifications
 * (`白羽令旗 = 阴·0`, `玄甲黑旗 = 阳·1`) and `server/crates/epoch-engine/src/qin_computer.rs`:
 * - 非门 (NOT) = 贰卒 (2 soldiers: 1 input observer, 1 inverted output flagger)
 * - 与门、或门、与非、或非、异或、同或、三态 = 叁卒 (3 soldiers each)
 * - Strict 0-emoji Guofeng bronze-lacquer editorial typography.
 */

import { escapeHtml } from '../chronicle/formatters.ts';
import {
  type CircuitEvalSummary,
  type CommandPayload,
  type LogicGateKind,
  type LogicGateSpec,
  type SignalRef,
  gateSoldierCount,
} from '../net/protocol.ts';

export type BinaryBit = 0 | 1;
export type TriStateVal = 0 | 1 | null;

export interface Qin1LocalEvalResult {
  valid: boolean;
  error: string | null;
  gateCount: number;
  totalSoldiers: number;
  gateValues: Map<number, TriStateVal>;
  gateLayers: Map<number, number>;
  maxLayer: number;
  isSequentialFeedback: boolean;
  outputGateIds: number[];
  outputBits: number[];
  outputUnsignedValue: bigint;
  outputUnsignedNumber: number;
}

export interface Qin1Blueprint {
  id: string;
  label: string;
  shortLabel: string;
  description: string;
  pinLabels: [string, string, string, string];
  defaultInputs: [BinaryBit, BinaryBit, BinaryBit, BinaryBit];
  gates: LogicGateSpec[];
}

export interface Qin1ServerAckInfo {
  clientSeq: number;
  accepted: boolean;
  code: string;
  message: string;
  circuitEval: CircuitEvalSummary | null;
}

export interface Qin1WorkbenchCallbacks {
  getSettlementId: () => string;
  dispatchCircuit: (
    payload: Extract<CommandPayload, { cmd: 'COMMIT_CIRCUIT' }>,
  ) => { status: 'SENT'; seq: number } | { status: 'ELEVATING' } | { status: 'OFFLINE'; reason: string };
}

const ALL_GATE_KINDS: LogicGateKind[] = [
  'NOT',
  'AND',
  'OR',
  'NAND',
  'NOR',
  'XOR',
  'XNOR',
  'TRI_STATE',
];

const PRIMARY_INPUT_COUNT = 4;

const PALETTE = {
  bgLacquer: '#0D0A09',
  bgXuanInk: '#15110E',
  bgHeader: '#211913',
  gridMinor: 'rgba(200, 155, 84, 0.08)',
  gridMajor: 'rgba(200, 155, 84, 0.16)',
  bronzeDim: '#7A5A2B',
  gold: '#C89B54',
  goldBright: '#EBD19B',
  textIvory: '#EFE6D5',
  textMuted: '#B8A88C',
  textDim: '#7E6E56',
  whiteFlag: '#EFE6D5',
  whiteFlagBorder: '#B8A88C',
  whiteFlagText: '#15110E',
  blackFlag: '#110E0C',
  blackFlagBorder: '#C89B54',
  blackFlagText: '#EBD19B',
  wireZero: '#B8A88C',
  wireOne: '#C89B54',
  wireHiZ: '#7E6E56',
  cinnabar: '#A83226',
  vermilion: '#CC3E30',
  jade: '#4E8A7B',
  celadon: '#75B5A4',
  serif: '"Noto Serif SC", "STZhongsong", "Songti SC", "KaiTi", serif',
};

function formatGateNameCn(kind: LogicGateKind): string {
  switch (kind) {
    case 'NOT':
      return '非门';
    case 'AND':
      return '与门';
    case 'OR':
      return '或门';
    case 'NAND':
      return '与非';
    case 'NOR':
      return '或非';
    case 'XOR':
      return '异或';
    case 'XNOR':
      return '同或';
    case 'TRI_STATE':
      return '三态';
  }
}

function formatGateOptionCn(kind: LogicGateKind): string {
  const soldiers = kind === 'NOT' ? '贰卒' : '叁卒';
  return `${formatGateNameCn(kind)} (${soldiers})`;
}

function formatSoldierBadgeCn(kind: LogicGateKind): string {
  return kind === 'NOT' ? '贰卒' : '叁卒';
}

function expectedArity(kind: LogicGateKind): 1 | 2 {
  return kind === 'NOT' ? 1 : 2;
}

function cloneGates(gates: LogicGateSpec[]): LogicGateSpec[] {
  return gates.map((g) => ({
    gate_id: g.gate_id,
    kind: g.kind,
    inputs: g.inputs.map((inp) => ({ ...inp })),
    is_output: g.is_output,
  }));
}

/** 大秦「秦一号」四大典藏军阵蓝图（严格核对门数与士卒编制） */
export const QIN1_BLUEPRINTS: Qin1Blueprint[] = [
  {
    id: 'half-adder',
    label: '半加初阵（贰门 · 陆名秦卒）',
    shortLabel: '半加初阵（贰门 · 陆卒）',
    description: '和＝甲 异或 乙，进位＝甲 与 乙。秦一号人列算阵入门典式。',
    pinLabels: ['甲', '乙', '虚位', '虚位'],
    defaultInputs: [1, 1, 0, 0],
    gates: [
      {
        gate_id: 0,
        kind: 'XOR',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 1 },
        ],
        is_output: true,
      },
      {
        gate_id: 1,
        kind: 'AND',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 1 },
        ],
        is_output: true,
      },
    ],
  },
  {
    id: 'full-adder',
    label: '一位全加正阵（伍门 · 拾伍名秦卒）',
    shortLabel: '一位全加正阵（伍门 · 拾伍卒）',
    description: '入令［甲、乙、进位］，出列［和、高进位］低位优先。',
    pinLabels: ['甲', '乙', '进位', '虚位'],
    defaultInputs: [1, 1, 1, 0],
    gates: [
      {
        gate_id: 0,
        kind: 'XOR',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 1 },
        ],
        is_output: false,
      },
      {
        gate_id: 1,
        kind: 'AND',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 1 },
        ],
        is_output: false,
      },
      {
        gate_id: 2,
        kind: 'XOR',
        inputs: [
          { src: 'gate_output', idx: 0 },
          { src: 'primary_input', idx: 2 },
        ],
        is_output: true,
      },
      {
        gate_id: 3,
        kind: 'AND',
        inputs: [
          { src: 'gate_output', idx: 0 },
          { src: 'primary_input', idx: 2 },
        ],
        is_output: false,
      },
      {
        gate_id: 4,
        kind: 'OR',
        inputs: [
          { src: 'gate_output', idx: 1 },
          { src: 'gate_output', idx: 3 },
        ],
        is_output: true,
      },
    ],
  },
  {
    id: 'orbital-delta-2bit',
    label: '二位行波算历阵（拾门 · 叁拾名秦卒）',
    shortLabel: '二位行波算历阵（拾门 · 叁拾卒）',
    description: '双全加阵级联，算［甲零、甲壹］＋［乙零、乙壹］，出列三位历算结果。',
    pinLabels: ['甲零', '甲壹', '乙零', '乙壹'],
    defaultInputs: [1, 1, 1, 0],
    gates: [
      {
        gate_id: 0,
        kind: 'XOR',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 2 },
        ],
        is_output: false,
      },
      {
        gate_id: 1,
        kind: 'AND',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 2 },
        ],
        is_output: false,
      },
      {
        gate_id: 2,
        kind: 'XOR',
        inputs: [
          { src: 'gate_output', idx: 0 },
          { src: 'const_bit', idx: 0 },
        ],
        is_output: true,
      },
      {
        gate_id: 3,
        kind: 'AND',
        inputs: [
          { src: 'gate_output', idx: 0 },
          { src: 'const_bit', idx: 0 },
        ],
        is_output: false,
      },
      {
        gate_id: 4,
        kind: 'OR',
        inputs: [
          { src: 'gate_output', idx: 1 },
          { src: 'gate_output', idx: 3 },
        ],
        is_output: false,
      },
      {
        gate_id: 5,
        kind: 'XOR',
        inputs: [
          { src: 'primary_input', idx: 1 },
          { src: 'primary_input', idx: 3 },
        ],
        is_output: false,
      },
      {
        gate_id: 6,
        kind: 'AND',
        inputs: [
          { src: 'primary_input', idx: 1 },
          { src: 'primary_input', idx: 3 },
        ],
        is_output: false,
      },
      {
        gate_id: 7,
        kind: 'XOR',
        inputs: [
          { src: 'gate_output', idx: 5 },
          { src: 'gate_output', idx: 4 },
        ],
        is_output: true,
      },
      {
        gate_id: 8,
        kind: 'AND',
        inputs: [
          { src: 'gate_output', idx: 5 },
          { src: 'gate_output', idx: 4 },
        ],
        is_output: false,
      },
      {
        gate_id: 9,
        kind: 'OR',
        inputs: [
          { src: 'gate_output', idx: 6 },
          { src: 'gate_output', idx: 8 },
        ],
        is_output: true,
      },
    ],
  },
  {
    id: 'solar-parity-alarm',
    label: '双日奇偶示警阵（肆门 · 拾名秦卒）',
    shortLabel: '双日奇偶示警阵（肆门 · 拾卒）',
    description: '混编两座贰卒非门与叁卒异或、与非门，用于双日异常奇偶示警。',
    pinLabels: ['日影甲', '日影乙', '缄默', '虚位'],
    defaultInputs: [0, 1, 0, 0],
    gates: [
      {
        gate_id: 0,
        kind: 'NOT',
        inputs: [{ src: 'primary_input', idx: 0 }],
        is_output: false,
      },
      {
        gate_id: 1,
        kind: 'XOR',
        inputs: [
          { src: 'primary_input', idx: 0 },
          { src: 'primary_input', idx: 1 },
        ],
        is_output: true,
      },
      {
        gate_id: 2,
        kind: 'NOT',
        inputs: [{ src: 'primary_input', idx: 2 }],
        is_output: false,
      },
      {
        gate_id: 3,
        kind: 'NAND',
        inputs: [
          { src: 'gate_output', idx: 1 },
          { src: 'gate_output', idx: 2 },
        ],
        is_output: true,
      },
    ],
  },
];

function resolveSignal(
  sig: SignalRef,
  primaryInputs: readonly number[],
  gateIndexById: Map<number, number>,
  gateValues: readonly TriStateVal[],
): number {
  switch (sig.src) {
    case 'primary_input':
      return (primaryInputs[sig.idx] ?? 0) & 1;
    case 'gate_output': {
      const idx = gateIndexById.get(sig.idx);
      if (idx === undefined) return 0;
      const val = gateValues[idx];
      return val === null ? 0 : val & 1;
    }
    case 'const_bit':
      return sig.idx & 1;
  }
}

function evalSingleGate(
  gate: LogicGateSpec,
  primaryInputs: readonly number[],
  gateIndexById: Map<number, number>,
  gateValues: readonly TriStateVal[],
): TriStateVal {
  const a = resolveSignal(gate.inputs[0], primaryInputs, gateIndexById, gateValues);
  if (gate.kind === 'NOT') {
    return (1 - a) as BinaryBit;
  }
  const b = resolveSignal(gate.inputs[1], primaryInputs, gateIndexById, gateValues);
  switch (gate.kind) {
    case 'AND':
      return (a & b) as BinaryBit;
    case 'OR':
      return (a | b) as BinaryBit;
    case 'NAND':
      return (1 - (a & b)) as BinaryBit;
    case 'NOR':
      return (1 - (a | b)) as BinaryBit;
    case 'XOR':
      return (a ^ b) as BinaryBit;
    case 'XNOR':
      return (1 - (a ^ b)) as BinaryBit;
    case 'TRI_STATE':
      return b === 1 ? (a as BinaryBit) : null;
  }
}

/**
 * Exact TypeScript mirror of `epoch-engine/src/qin_computer.rs::simulate_qin1_circuit`.
 * Evaluates both pure combinational DAGs (Kahn topological order) and sequential feedback loops
 * (double-buffered synchronous cycles), while computing layered schematic depth coordinates.
 */
export function evaluateQin1Local(
  primaryInputs: readonly BinaryBit[],
  gates: readonly LogicGateSpec[],
  evalCycles = 1,
): Qin1LocalEvalResult {
  const emptyResult = (error: string): Qin1LocalEvalResult => ({
    valid: false,
    error,
    gateCount: gates.length,
    totalSoldiers: gates.reduce((sum, g) => sum + gateSoldierCount(g.kind), 0),
    gateValues: new Map(),
    gateLayers: new Map(),
    maxLayer: 0,
    isSequentialFeedback: false,
    outputGateIds: [],
    outputBits: [],
    outputUnsignedValue: 0n,
    outputUnsignedNumber: 0,
  });

  if (gates.length === 0) {
    return emptyResult('阵图至少须编设一座逻辑门。');
  }
  if (evalCycles < 1 || evalCycles > 10_000) {
    return emptyResult(`周天轮数须介于 1 至 10000（实得 ${evalCycles}）。`);
  }

  const gateIndexById = new Map<number, number>();
  let totalSoldiers = 0;
  const outputIndices: number[] = [];

  for (let i = 0; i < gates.length; i += 1) {
    const gate = gates[i];
    if (gateIndexById.has(gate.gate_id)) {
      return emptyResult(`阵号重复：${gate.gate_id}号门。`);
    }
    gateIndexById.set(gate.gate_id, i);
    const req = expectedArity(gate.kind);
    if (gate.inputs.length !== req) {
      return emptyResult(
        `${gate.kind}门（阵号 ${gate.gate_id}）须接 ${req} 路入旗，实得 ${gate.inputs.length} 路。`,
      );
    }
    totalSoldiers += gateSoldierCount(gate.kind);
    if (gate.is_output) {
      outputIndices.push(i);
    }
  }

  if (outputIndices.length === 0) {
    return emptyResult('请至少指定一座门阵作为「出列」信号。');
  }

  const inDegree = new Array<number>(gates.length).fill(0);
  const dependents: number[][] = Array.from({ length: gates.length }, () => []);

  for (let i = 0; i < gates.length; i += 1) {
    const gate = gates[i];
    for (const sig of gate.inputs) {
      if (sig.src === 'primary_input') {
        if (sig.idx < 0 || sig.idx >= primaryInputs.length) {
          return emptyResult(
            `阵号 ${gate.gate_id} 引用越界帅令旗位 ${sig.idx}。`,
          );
        }
      } else if (sig.src === 'gate_output') {
        const srcIdx = gateIndexById.get(sig.idx);
        if (srcIdx === undefined) {
          return emptyResult(
            `阵号 ${gate.gate_id} 引用未知前驱门阵 ${sig.idx}。`,
          );
        }
        dependents[srcIdx].push(i);
        inDegree[i] += 1;
      } else if (sig.src === 'const_bit') {
        if (sig.idx !== 0 && sig.idx !== 1) {
          return emptyResult(`阵号 ${gate.gate_id} 存在非法常旗值 ${sig.idx}。`);
        }
      }
    }
  }

  // Kahn topological sort & depth layer computation
  const queue: number[] = [];
  const layerByIdx = new Array<number>(gates.length).fill(0);
  for (let i = 0; i < gates.length; i += 1) {
    if (inDegree[i] === 0) queue.push(i);
  }

  const topoOrder: number[] = [];
  let head = 0;
  while (head < queue.length) {
    const u = queue[head++];
    topoOrder.push(u);
    for (const v of dependents[u]) {
      if (layerByIdx[u] + 1 > layerByIdx[v]) {
        layerByIdx[v] = layerByIdx[u] + 1;
      }
      inDegree[v] -= 1;
      if (inDegree[v] === 0) {
        queue.push(v);
      }
    }
  }

  const isSequentialFeedback = topoOrder.length !== gates.length;

  if (isSequentialFeedback) {
    for (let i = 0; i < gates.length; i += 1) {
      if (inDegree[i] > 0) {
        let best = 0;
        for (const sig of gates[i].inputs) {
          if (sig.src === 'gate_output') {
            const srcIdx = gateIndexById.get(sig.idx);
            if (srcIdx !== undefined && srcIdx < i) {
              best = Math.max(best, layerByIdx[srcIdx] + 1);
            }
          }
        }
        layerByIdx[i] = best;
      }
    }
  }

  const values: TriStateVal[] = new Array<TriStateVal>(gates.length).fill(0);
  if (!isSequentialFeedback) {
    for (let cycle = 0; cycle < evalCycles; cycle += 1) {
      for (const idx of topoOrder) {
        values[idx] = evalSingleGate(gates[idx], primaryInputs, gateIndexById, values);
      }
    }
  } else {
    const nextValues: TriStateVal[] = new Array<TriStateVal>(gates.length).fill(0);
    for (let cycle = 0; cycle < evalCycles; cycle += 1) {
      for (let idx = 0; idx < gates.length; idx += 1) {
        nextValues[idx] = evalSingleGate(gates[idx], primaryInputs, gateIndexById, values);
      }
      for (let idx = 0; idx < gates.length; idx += 1) {
        values[idx] = nextValues[idx];
      }
    }
  }

  const gateValues = new Map<number, TriStateVal>();
  const gateLayers = new Map<number, number>();
  let maxLayer = 0;
  for (let i = 0; i < gates.length; i += 1) {
    gateValues.set(gates[i].gate_id, values[i]);
    gateLayers.set(gates[i].gate_id, layerByIdx[i]);
    if (layerByIdx[i] > maxLayer) maxLayer = layerByIdx[i];
  }

  const outputGateIds: number[] = [];
  const outputBits: number[] = [];
  let outputUnsignedValue = 0n;
  for (let bitPos = 0; bitPos < outputIndices.length; bitPos += 1) {
    const idx = outputIndices[bitPos];
    outputGateIds.push(gates[idx].gate_id);
    const val = values[idx];
    const bit = val === null ? 0 : val & 1;
    outputBits.push(bit);
    if (bitPos < 64 && bit === 1) {
      outputUnsignedValue |= 1n << BigInt(bitPos);
    }
  }

  return {
    valid: true,
    error: null,
    gateCount: gates.length,
    totalSoldiers,
    gateValues,
    gateLayers,
    maxLayer,
    isSequentialFeedback,
    outputGateIds,
    outputBits,
    outputUnsignedValue,
    outputUnsignedNumber: Number(outputUnsignedValue),
  };
}

interface Point {
  x: number;
  y: number;
}

interface GateBoxLayout {
  gate: LogicGateSpec;
  x: number;
  y: number;
  w: number;
  h: number;
  inPorts: Point[];
  outPort: Point;
  outputBitIndex: number;
}

interface WireTrace {
  points: Point[];
  signal: TriStateVal;
  isFeedback: boolean;
  phaseSeed: number;
}

export class Qin1Workbench {
  private readonly container: HTMLElement;
  private readonly callbacks: Qin1WorkbenchCallbacks;

  private activeBlueprintId = QIN1_BLUEPRINTS[1].id;
  private formationName = 'qin1-full-adder';
  private primaryInputs: [BinaryBit, BinaryBit, BinaryBit, BinaryBit] = [1, 1, 1, 0];
  private gates: LogicGateSpec[] = cloneGates(QIN1_BLUEPRINTS[1].gates);
  private evalCycles = 1;
  private newGateKind: LogicGateKind = 'XOR';
  private latestEval: Qin1LocalEvalResult;

  private dispatchStatus:
    | 'IDLE'
    | 'ELEVATING'
    | 'AWAITING_ACK'
    | 'VERIFIED'
    | 'ERROR' = 'IDLE';
  private dispatchMessage = '虎符已备，静候呈交咸阳／朝歌中枢演验。';
  private pendingSeq: number | null = null;
  private lastAck: Qin1ServerAckInfo | null = null;
  private lastDispatchedFormationId: string | null = null;

  private canvas: HTMLCanvasElement | null = null;
  private ctx: CanvasRenderingContext2D | null = null;
  private resizeObserver: ResizeObserver | null = null;
  private canvasCssWidth = 960;
  private canvasCssHeight = 360;

  constructor(container: HTMLElement, callbacks: Qin1WorkbenchCallbacks) {
    this.container = container;
    this.callbacks = callbacks;
    this.latestEval = evaluateQin1Local(this.primaryInputs, this.gates, this.evalCycles);
    this.mountDom();
    this.bindEvents();
    this.renderAll();
  }

  public destroy(): void {
    this.resizeObserver?.disconnect();
    this.resizeObserver = null;
  }

  public getLastDispatchedFormationId(): string | null {
    return this.lastDispatchedFormationId;
  }

  /** Called by `main.ts` when an auto-elevated `COMMIT_CIRCUIT` is finally transmitted. */
  public notifyAutoDispatched(seq: number): void {
    this.pendingSeq = seq;
    this.dispatchStatus = 'AWAITING_ACK';
    this.dispatchMessage = `已晋授执旗司官衔，虎符第 ${seq} 号传令已发，静候中枢御览回执……`;
    this.renderDispatchStatus();
  }

  /** Called by `main.ts` if elevation fails or link disconnects before flush. */
  public notifyDispatchAborted(reason: string): void {
    this.pendingSeq = null;
    this.dispatchStatus = 'ERROR';
    this.dispatchMessage = `传令中断：${reason}`;
    this.renderDispatchStatus();
  }

  /** Called by `main.ts` whenever a `COMMAND_ACK` arrives from the server. */
  public handleServerAck(ack: Qin1ServerAckInfo): boolean {
    const matchesPending = this.pendingSeq !== null && ack.clientSeq === this.pendingSeq;
    const isCircuitAck = ack.circuitEval !== null;
    if (!matchesPending && !isCircuitAck) {
      return false;
    }

    this.lastAck = ack;
    if (matchesPending) {
      this.pendingSeq = null;
    }

    if (ack.accepted) {
      this.dispatchStatus = 'VERIFIED';
      this.dispatchMessage = `中枢御览回执 #${ack.clientSeq}［${ack.code}］：${ack.message}`;
    } else {
      this.dispatchStatus = 'ERROR';
      this.dispatchMessage = `中枢驳回 #${ack.clientSeq}［${ack.code}］：${ack.message}`;
    }
    this.renderDispatchStatus();
    this.renderVerificationSummary();
    return matchesPending || isCircuitAck;
  }

  /** Called every animation frame by `main.ts` to animate 轻骑兵驿传总线 pulses. */
  public renderFrame(timeSec: number): void {
    this.drawSchematicCanvas(timeSec);
  }

  private getCurrentPinLabels(): [string, string, string, string] {
    const bp = QIN1_BLUEPRINTS.find((b) => b.id === this.activeBlueprintId);
    if (bp) return bp.pinLabels;
    return ['令旗甲', '令旗乙', '令旗丙', '令旗丁'];
  }

  private recompute(): void {
    this.latestEval = evaluateQin1Local(this.primaryInputs, this.gates, this.evalCycles);
  }

  private mountDom(): void {
    const blueprintButtons = QIN1_BLUEPRINTS.map(
      (bp) =>
        `<button class="btn qin1-bp-btn" data-bp="${escapeHtml(bp.id)}" type="button" title="${escapeHtml(bp.description)}" style="font-family:${PALETTE.serif};border-color:#7A5A2B;color:#EFE6D5;background:#0D0A09">${escapeHtml(bp.label)}</button>`,
    ).join('');

    const kindOptions = ALL_GATE_KINDS.map(
      (k) =>
        `<option value="${k}"${k === this.newGateKind ? ' selected' : ''}>${escapeHtml(formatGateOptionCn(k))}</option>`,
    ).join('');

    this.container.innerHTML = `
      <div class="panel-header" style="background:#15110E;border-bottom:1px solid #7A5A2B;font-family:${PALETTE.serif}">
        <span class="panel-title" style="color:#EFE6D5;letter-spacing:0.1em">卷陆 · 大秦「秦一号」三千万玄甲旗阵推演案</span>
        <div class="qin1-header-meta">
          <span class="panel-meta" style="color:#B8A88C">白羽令旗（阴·0） · 玄甲黑旗（阳·1） · 非门贰卒 · 余门叁卒</span>
          <span id="qin1-eval-badge" class="badge badge-brass" style="border-color:#C89B54;color:#EBD19B;background:#0D0A09">5门 · 15卒</span>
        </div>
      </div>

      <div class="panel-body qin1-body" style="background:#0D0A09;font-family:${PALETTE.serif}">
        <div class="qin1-toolbar">
          <div class="qin1-toolbar-group">
            <span class="kpi-label" style="color:#C89B54">典藏军阵蓝图</span>
            <div class="qin1-bp-row" id="qin1-blueprints">
              ${blueprintButtons}
            </div>
          </div>
        </div>

        <div class="qin1-controls-grid">
          <div class="qin1-card" style="background:#15110E;border:1px solid #7A5A2B">
            <div class="decree-card-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.22)">
              <span>帅台主入令旗（甲／乙／丙／丁）</span>
              <span id="qin1-bp-desc" style="color:#B8A88C;font-weight:400"></span>
            </div>
            <div id="qin1-input-flags" class="qin1-flag-strip"></div>
          </div>

          <div class="qin1-card qin1-dispatch-card" style="background:#15110E;border:1px solid #7A5A2B">
            <div class="decree-card-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.22)">
              <span>朝歌／咸阳中枢核定呈递</span>
              <span class="tabular" id="qin1-cycles-readout" style="color:#B8A88C;font-family:${PALETTE.serif}">推演周天：1 轮</span>
            </div>
            <div class="row qin1-dispatch-row">
              <label class="kpi-label" for="qin1-formation-name" style="color:#B8A88C">军阵名号</label>
              <input id="qin1-formation-name" class="input row-grow" type="text" maxlength="48" value="${escapeHtml(this.formationName)}" style="background:#0D0A09;border-color:#7A5A2B;color:#EFE6D5" />
              <label class="kpi-label" for="qin1-eval-cycles" style="color:#B8A88C">轮数</label>
              <select id="qin1-eval-cycles" class="select qin1-cycles-select" style="background:#0D0A09;border-color:#7A5A2B;color:#EFE6D5;font-family:${PALETTE.serif}">
                <option value="1" selected>1 轮</option>
                <option value="4">4 轮</option>
                <option value="16">16 轮</option>
                <option value="120">120 轮</option>
              </select>
            </div>
            <div class="row qin1-dispatch-actions">
              <button id="qin1-btn-dispatch" class="btn btn-brass qin1-dispatch-btn" type="button" style="font-family:${PALETTE.serif};border-color:#C89B54;color:#EFE6D5;background:rgba(168,50,38,0.28);letter-spacing:0.06em">「 执大秦虎符传令 · 呈交秦皇御览 」</button>
            </div>
            <div id="qin1-dispatch-status" class="qin1-status-line" style="color:#B8A88C">虎符已备，静候传令。</div>
          </div>
        </div>

        <div class="qin1-canvas-frame" style="border:1px solid #7A5A2B;background:#0D0A09">
          <div class="qin1-canvas-head" style="background:#15110E;border-bottom:1px solid rgba(200,155,84,0.22)">
            <span class="panel-meta" style="color:#C89B54">沙盘总览 · 玄甲旗阵与轻骑兵驿传总线</span>
            <span id="qin1-canvas-meta" class="panel-meta" style="color:#B8A88C">组合阵法</span>
          </div>
          <canvas id="qin1-canvas" class="qin1-canvas"></canvas>
          <div class="qin1-canvas-legend" style="background:#15110E;border-top:1px solid rgba(200,155,84,0.22);color:#B8A88C">
            <span class="qin1-legend-item"><span class="qin1-swatch" style="background:#EFE6D5;border:1px solid #B8A88C"></span>白羽令旗 (阴·0)</span>
            <span class="qin1-legend-item"><span class="qin1-swatch" style="background:#110E0C;border:1px solid #C89B54"></span>玄甲黑旗 (阳·1)</span>
            <span class="qin1-legend-item"><span class="qin1-swatch" style="background:#2A231B;border:1px dashed #B8A88C"></span>三态高阻 (悬)</span>
            <span class="qin1-legend-item"><span class="qin1-swatch" style="background:#CC3E30"></span>时序回环总线</span>
            <span class="qin1-legend-right" style="color:#7E6E56">注：后备士卒自动补位替换力竭旗手</span>
          </div>
        </div>

        <div class="qin1-lower-grid">
          <div class="qin1-card" style="background:#15110E;border:1px solid #7A5A2B">
            <div class="decree-card-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.22)">
              <span>军阵自编案台</span>
              <div class="row">
                <select id="qin1-new-kind" class="select qin1-add-select" style="background:#0D0A09;border-color:#7A5A2B;color:#EFE6D5;font-family:${PALETTE.serif}">${kindOptions}</select>
                <button id="qin1-btn-add-gate" class="btn btn-brass" type="button" style="font-family:${PALETTE.serif};border-color:#C89B54;color:#EBD19B;background:#1D1712">「 增设门阵 」</button>
              </div>
            </div>
            <div class="table-wrap qin1-composer-wrap">
              <table class="tech-table qin1-composer-table" style="font-family:${PALETTE.serif}">
                <thead>
                  <tr style="color:#C89B54">
                    <th>阵号</th>
                    <th>门阵制式</th>
                    <th>甲路入旗</th>
                    <th>乙路／使能</th>
                    <th>旗色</th>
                    <th>出列</th>
                    <th>调遣</th>
                  </tr>
                </thead>
                <tbody id="qin1-gates-tbody"></tbody>
              </table>
            </div>
            <div id="qin1-validation-bar" class="qin1-validation-ok" style="color:#75B5A4">阵图合律</div>
          </div>

          <div class="qin1-card" style="background:#15110E;border:1px solid #7A5A2B">
            <div class="decree-card-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.22)">
              <span>本案沙盘推演值 · 对校中枢核定真值</span>
              <span id="qin1-match-badge" class="badge" style="font-family:${PALETTE.serif};border-color:#7A5A2B;color:#B8A88C;background:#0D0A09">尚待虎符回执</span>
            </div>
            <div id="qin1-verification-grid" class="qin1-verification-grid"></div>
          </div>
        </div>
      </div>
    `;

    this.canvas = this.container.querySelector('#qin1-canvas');
    if (this.canvas) {
      this.ctx = this.canvas.getContext('2d');
      this.updateCanvasSize();
      if (typeof ResizeObserver !== 'undefined') {
        this.resizeObserver = new ResizeObserver(() => {
          this.updateCanvasSize();
        });
        this.resizeObserver.observe(this.canvas);
      }
    }
  }

  private updateCanvasSize(): void {
    if (!this.canvas) return;
    const rect = this.canvas.getBoundingClientRect();
    const w = Math.max(320, Math.round(rect.width || this.canvas.parentElement?.clientWidth || 960));
    const desiredH = this.computeCanvasDesiredHeight();
    this.canvasCssWidth = w;
    this.canvasCssHeight = desiredH;
    this.canvas.style.height = `${desiredH}px`;

    const dpr = Math.min(window.devicePixelRatio || 1, 2.5);
    const targetW = Math.round(w * dpr);
    const targetH = Math.round(desiredH * dpr);
    if (this.canvas.width !== targetW || this.canvas.height !== targetH) {
      this.canvas.width = targetW;
      this.canvas.height = targetH;
    }
  }

  private computeCanvasDesiredHeight(): number {
    const colCounts = new Map<number, number>();
    for (const g of this.gates) {
      const layer = this.latestEval.gateLayers.get(g.gate_id) ?? 0;
      colCounts.set(layer, (colCounts.get(layer) ?? 0) + 1);
    }
    let maxRows = PRIMARY_INPUT_COUNT;
    for (const count of colCounts.values()) {
      if (count > maxRows) maxRows = count;
    }
    return Math.max(336, Math.min(590, 102 + maxRows * 74));
  }

  private bindEvents(): void {
    this.container.querySelectorAll<HTMLButtonElement>('.qin1-bp-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        const bpId = btn.dataset.bp;
        if (bpId) this.loadBlueprint(bpId);
      });
    });

    const nameInput = this.container.querySelector<HTMLInputElement>('#qin1-formation-name');
    nameInput?.addEventListener('input', () => {
      this.formationName = nameInput.value;
    });

    const cyclesSel = this.container.querySelector<HTMLSelectElement>('#qin1-eval-cycles');
    cyclesSel?.addEventListener('change', () => {
      this.evalCycles = Math.max(1, Math.min(10_000, Number(cyclesSel.value) || 1));
      const readout = this.container.querySelector('#qin1-cycles-readout');
      if (readout) readout.textContent = `推演周天：${this.evalCycles} 轮`;
      this.recompute();
      this.renderEvalHeaders();
      this.renderGateComposer();
      this.renderVerificationSummary();
    });

    const newKindSel = this.container.querySelector<HTMLSelectElement>('#qin1-new-kind');
    newKindSel?.addEventListener('change', () => {
      this.newGateKind = newKindSel.value as LogicGateKind;
    });

    this.container.querySelector('#qin1-btn-add-gate')?.addEventListener('click', () => {
      this.addGate(this.newGateKind);
    });

    this.container.querySelector('#qin1-btn-dispatch')?.addEventListener('click', () => {
      this.dispatchCurrentCircuit();
    });

    this.container.querySelector('#qin1-input-flags')?.addEventListener('click', (ev) => {
      const btn = (ev.target as HTMLElement).closest<HTMLButtonElement>('[data-pi-idx]');
      if (!btn) return;
      const idx = Number(btn.dataset.piIdx);
      if (idx < 0 || idx >= PRIMARY_INPUT_COUNT) return;
      this.primaryInputs[idx] = this.primaryInputs[idx] === 1 ? 0 : 1;
      this.recompute();
      this.renderPrimaryInputs();
      this.renderEvalHeaders();
      this.renderGateComposer();
      this.renderVerificationSummary();
    });

    const tbody = this.container.querySelector('#qin1-gates-tbody');
    tbody?.addEventListener('change', (ev) => {
      const target = ev.target as HTMLSelectElement;
      const rowIdx = Number(target.dataset.gateIdx);
      if (Number.isNaN(rowIdx) || rowIdx < 0 || rowIdx >= this.gates.length) return;
      const gate = this.gates[rowIdx];

      if (target.dataset.role === 'kind') {
        const nextKind = target.value as LogicGateKind;
        gate.kind = nextKind;
        if (nextKind === 'NOT') {
          gate.inputs = [gate.inputs[0] ?? { src: 'primary_input', idx: 0 }];
        } else if (gate.inputs.length < 2) {
          gate.inputs = [
            gate.inputs[0] ?? { src: 'primary_input', idx: 0 },
            { src: 'const_bit', idx: 0 },
          ];
        }
        this.activeBlueprintId = 'custom';
      } else if (target.dataset.role === 'inp0' || target.dataset.role === 'inp1') {
        const inpIdx = target.dataset.role === 'inp0' ? 0 : 1;
        const parsed = parseSignalOption(target.value);
        if (parsed) {
          gate.inputs[inpIdx] = parsed;
          this.activeBlueprintId = 'custom';
        }
      } else {
        return;
      }

      this.recompute();
      this.updateCanvasSize();
      this.renderAll();
    });

    tbody?.addEventListener('click', (ev) => {
      const btn = (ev.target as HTMLElement).closest<HTMLButtonElement>('button[data-action]');
      if (!btn) return;
      const rowIdx = Number(btn.dataset.gateIdx);
      if (Number.isNaN(rowIdx) || rowIdx < 0 || rowIdx >= this.gates.length) return;
      const action = btn.dataset.action;

      if (action === 'toggle-out') {
        this.gates[rowIdx].is_output = !this.gates[rowIdx].is_output;
        this.activeBlueprintId = 'custom';
      } else if (action === 'delete') {
        this.deleteGate(rowIdx);
      } else {
        return;
      }

      this.recompute();
      this.updateCanvasSize();
      this.renderAll();
    });
  }

  private loadBlueprint(bpId: string): void {
    const bp = QIN1_BLUEPRINTS.find((b) => b.id === bpId);
    if (!bp) return;
    this.activeBlueprintId = bp.id;
    this.formationName = `qin1-${bp.id}`;
    this.primaryInputs = [...bp.defaultInputs] as [BinaryBit, BinaryBit, BinaryBit, BinaryBit];
    this.gates = cloneGates(bp.gates);
    const nameInput = this.container.querySelector<HTMLInputElement>('#qin1-formation-name');
    if (nameInput) nameInput.value = this.formationName;
    this.recompute();
    this.updateCanvasSize();
    this.renderAll();
  }

  private addGate(kind: LogicGateKind): void {
    const maxId = this.gates.reduce((m, g) => Math.max(m, g.gate_id), -1);
    const nextId = maxId + 1;
    const prevGate = this.gates.length > 0 ? this.gates[this.gates.length - 1] : null;
    const input0: SignalRef = prevGate
      ? { src: 'gate_output', idx: prevGate.gate_id }
      : { src: 'primary_input', idx: 0 };
    const inputs: SignalRef[] =
      kind === 'NOT'
        ? [input0]
        : [input0, { src: 'primary_input', idx: Math.min(1, PRIMARY_INPUT_COUNT - 1) }];

    this.gates.push({
      gate_id: nextId,
      kind,
      inputs,
      is_output: this.gates.length === 0,
    });
    this.activeBlueprintId = 'custom';
    this.recompute();
    this.updateCanvasSize();
    this.renderAll();
  }

  private deleteGate(rowIdx: number): void {
    const removed = this.gates[rowIdx];
    this.gates.splice(rowIdx, 1);
    for (const g of this.gates) {
      g.inputs = g.inputs.map((sig) =>
        sig.src === 'gate_output' && sig.idx === removed.gate_id
          ? { src: 'const_bit', idx: 0 }
          : sig,
      );
    }
    this.activeBlueprintId = 'custom';
  }

  private dispatchCurrentCircuit(): void {
    this.recompute();
    if (!this.latestEval.valid) {
      this.dispatchStatus = 'ERROR';
      this.dispatchMessage = `阵图违律，不可呈递：${this.latestEval.error}`;
      this.renderDispatchStatus();
      return;
    }

    const baseName = this.formationName.trim().replace(/\s+/g, '-') || 'qin1-custom';
    const inputSuffix = this.primaryInputs.join('');
    const formationId = `${baseName}-${inputSuffix}`.slice(0, 64);
    const registerWidth = Math.max(1, Math.min(64, this.latestEval.outputBits.length));

    const payload: Extract<CommandPayload, { cmd: 'COMMIT_CIRCUIT' }> = {
      cmd: 'COMMIT_CIRCUIT',
      settlement_id: this.callbacks.getSettlementId(),
      formation_id: formationId,
      register_width: registerWidth,
      primary_inputs: [...this.primaryInputs],
      gates: cloneGates(this.gates),
      eval_cycles: this.evalCycles,
    };

    this.lastDispatchedFormationId = formationId;
    const outcome = this.callbacks.dispatchCircuit(payload);
    if (outcome.status === 'SENT') {
      this.pendingSeq = outcome.seq;
      this.dispatchStatus = 'AWAITING_ACK';
      this.dispatchMessage = `虎符第 ${outcome.seq} 号传令已发（${formationId}，${this.latestEval.totalSoldiers} 名秦卒），静候中枢御览回执……`;
    } else if (outcome.status === 'ELEVATING') {
      this.pendingSeq = null;
      this.dispatchStatus = 'ELEVATING';
      this.dispatchMessage = '正在自观星值守自动晋授执旗司官衔……';
    } else {
      this.pendingSeq = null;
      this.dispatchStatus = 'ERROR';
      this.dispatchMessage = outcome.reason;
    }
    this.renderDispatchStatus();
  }

  private renderAll(): void {
    this.renderBlueprintActiveState();
    this.renderPrimaryInputs();
    this.renderEvalHeaders();
    this.renderGateComposer();
    this.renderVerificationSummary();
    this.renderDispatchStatus();
  }

  private renderBlueprintActiveState(): void {
    this.container.querySelectorAll<HTMLButtonElement>('.qin1-bp-btn').forEach((btn) => {
      const isActive = btn.dataset.bp === this.activeBlueprintId;
      btn.classList.toggle('qin1-bp-active', isActive);
      btn.style.borderColor = isActive ? PALETTE.gold : PALETTE.bronzeDim;
      btn.style.background = isActive ? 'rgba(168,50,38,0.26)' : PALETTE.bgLacquer;
      btn.style.color = isActive ? PALETTE.goldBright : PALETTE.textIvory;
    });
    const descEl = this.container.querySelector('#qin1-bp-desc');
    if (descEl) {
      const bp = QIN1_BLUEPRINTS.find((b) => b.id === this.activeBlueprintId);
      descEl.textContent = bp ? bp.description : '自编旗阵图谱。';
    }
  }

  private renderPrimaryInputs(): void {
    const host = this.container.querySelector('#qin1-input-flags');
    if (!host) return;
    const pinLabels = this.getCurrentPinLabels();
    host.innerHTML = this.primaryInputs
      .map((bit, idx) => {
        const isBlack = bit === 1;
        const btnStyle = isBlack
          ? `border-color:#C89B54;background:#110E0C;color:#EBD19B;font-family:${PALETTE.serif}`
          : `border-color:#B8A88C;background:#241F1A;color:#EFE6D5;font-family:${PALETTE.serif}`;
        const clothStyle = isBlack
          ? 'background:#110E0C;color:#EBD19B;border:1px solid #C89B54;box-shadow:inset 0 0 0 1px #A83226'
          : 'background:#EFE6D5;color:#15110E;border:1px solid #B8A88C';
        return `
          <button class="qin1-flag-btn ${isBlack ? 'qin1-flag-btn-black' : 'qin1-flag-btn-white'}" data-pi-idx="${idx}" type="button" style="${btnStyle}">
            <span class="qin1-flag-pole">
              <span class="qin1-flag-cloth" style="${clothStyle}">${bit}</span>
            </span>
            <span class="qin1-flag-meta">
              <span class="qin1-flag-pin" style="color:${isBlack ? '#C89B54' : '#B8A88C'}">帅令${idx} · ${escapeHtml(pinLabels[idx])}</span>
              <span class="qin1-flag-name">${isBlack ? '玄甲黑旗 (阳·1)' : '白羽令旗 (阴·0)'}</span>
            </span>
          </button>
        `;
      })
      .join('');
  }

  private renderEvalHeaders(): void {
    const badge = this.container.querySelector<HTMLElement>('#qin1-eval-badge');
    if (badge) {
      badge.textContent = `${this.latestEval.gateCount}门 · ${this.latestEval.totalSoldiers}名秦卒`;
      badge.className = `badge ${this.latestEval.valid ? 'badge-brass' : 'badge-alert'}`;
      badge.style.borderColor = this.latestEval.valid ? PALETTE.gold : PALETTE.vermilion;
      badge.style.color = this.latestEval.valid ? PALETTE.goldBright : PALETTE.textIvory;
    }
    const meta = this.container.querySelector('#qin1-canvas-meta');
    if (meta) {
      if (!this.latestEval.valid) {
        meta.textContent = '阵图违律';
      } else if (this.latestEval.isSequentialFeedback) {
        meta.textContent = `时序回环阵 · 演 ${this.evalCycles} 轮`;
      } else {
        meta.textContent = `组合阵法 · ${this.latestEval.maxLayer + 1} 层军列 · 演 ${this.evalCycles} 轮`;
      }
    }
    const valBar = this.container.querySelector<HTMLElement>('#qin1-validation-bar');
    if (valBar) {
      if (this.latestEval.valid) {
        valBar.className = 'qin1-validation-ok';
        valBar.style.color = PALETTE.celadon;
        const bits = this.latestEval.outputBits.join('');
        valBar.textContent = `阵图合律 · ${this.latestEval.gateCount} 门 ${this.latestEval.totalSoldiers} 名秦卒 · 出列［${bits}］（低位序）＝ ${this.latestEval.outputUnsignedValue.toString()}`;
      } else {
        valBar.className = 'qin1-validation-err';
        valBar.style.color = PALETTE.vermilion;
        valBar.textContent = `阵图违律 · ${this.latestEval.error ?? '未知谬误'}`;
      }
    }
  }

  private renderGateComposer(): void {
    const tbody = this.container.querySelector('#qin1-gates-tbody');
    if (!tbody) return;

    if (this.gates.length === 0) {
      tbody.innerHTML = `<tr><td colspan="7" style="color:#7E6E56;text-align:center;padding:12px">当前空阵，请点选「增设门阵」或载入典藏军阵蓝图。</td></tr>`;
      return;
    }

    tbody.innerHTML = this.gates
      .map((gate, idx) => {
        const val = this.latestEval.gateValues.get(gate.gate_id);
        const flagPill =
          val === undefined
            ? '<span class="qin1-pill-hiz" style="color:#7E6E56">--</span>'
            : val === null
              ? '<span class="qin1-pill-hiz" style="border:1px dashed #B8A88C;color:#B8A88C">悬·高阻</span>'
              : val === 1
                ? '<span style="display:inline-block;padding:1px 6px;background:#110E0C;border:1px solid #C89B54;color:#EBD19B;font-size:10px">阳·1 玄甲</span>'
                : '<span style="display:inline-block;padding:1px 6px;background:#EFE6D5;border:1px solid #B8A88C;color:#15110E;font-size:10px">阴·0 白羽</span>';

        const outPos = this.latestEval.outputGateIds.indexOf(gate.gate_id);
        const outBtnLabel = gate.is_output && outPos >= 0 ? `出列[${outPos}]` : gate.is_output ? '出列' : '内传';

        const kindOpts = ALL_GATE_KINDS.map(
          (k) =>
            `<option value="${k}"${k === gate.kind ? ' selected' : ''}>${escapeHtml(formatGateOptionCn(k))}</option>`,
        ).join('');

        const selectStyle = `background:#0D0A09;border-color:#7A5A2B;color:#EFE6D5;font-family:${PALETTE.serif}`;
        const inp0Html = `<select class="select qin1-cell-select" data-gate-idx="${idx}" data-role="inp0" style="${selectStyle}">${this.buildSignalOptions(gate.inputs[0], gate.gate_id)}</select>`;
        const inp1Html =
          gate.kind === 'NOT'
            ? '<span style="color:#7E6E56">免接（贰卒）</span>'
            : `<select class="select qin1-cell-select" data-gate-idx="${idx}" data-role="inp1" style="${selectStyle}">${this.buildSignalOptions(gate.inputs[1] ?? { src: 'const_bit', idx: 0 }, gate.gate_id)}</select>`;

        return `
          <tr>
            <td style="color:#C89B54">门${gate.gate_id}</td>
            <td><select class="select qin1-cell-select" data-gate-idx="${idx}" data-role="kind" style="${selectStyle}">${kindOpts}</select></td>
            <td>${inp0Html}</td>
            <td>${inp1Html}</td>
            <td>${flagPill}</td>
            <td>
              <button class="btn qin1-mini-btn ${gate.is_output ? 'btn-brass' : ''}" data-gate-idx="${idx}" data-action="toggle-out" type="button" style="font-family:${PALETTE.serif};${gate.is_output ? 'border-color:#C89B54;color:#EBD19B;background:rgba(168,50,38,0.2)' : 'border-color:#7A5A2B;color:#B8A88C;background:#0D0A09'}">${outBtnLabel}</button>
            </td>
            <td>
              <button class="btn btn-danger qin1-mini-btn" data-gate-idx="${idx}" data-action="delete" type="button" style="font-family:${PALETTE.serif};border-color:#A83226;color:#EFE6D5;background:rgba(168,50,38,0.22)">撤阵</button>
            </td>
          </tr>
        `;
      })
      .join('');
  }

  private buildSignalOptions(selected: SignalRef, currentGateId: number): string {
    const pinLabels = this.getCurrentPinLabels();
    const parts: string[] = [];

    for (let i = 0; i < PRIMARY_INPUT_COUNT; i += 1) {
      const sel = selected.src === 'primary_input' && selected.idx === i ? ' selected' : '';
      parts.push(
        `<option value="pi:${i}"${sel}>帅令${i}（${escapeHtml(pinLabels[i])}）</option>`,
      );
    }

    parts.push(
      `<option value="c:0"${selected.src === 'const_bit' && selected.idx === 0 ? ' selected' : ''}>常阴 0（白羽）</option>`,
    );
    parts.push(
      `<option value="c:1"${selected.src === 'const_bit' && selected.idx === 1 ? ' selected' : ''}>常阳 1（玄甲）</option>`,
    );

    const priorGates = this.gates.filter((g) => g.gate_id < currentGateId);
    const laterGates = this.gates.filter((g) => g.gate_id > currentGateId);

    for (const g of priorGates) {
      const sel = selected.src === 'gate_output' && selected.idx === g.gate_id ? ' selected' : '';
      parts.push(`<option value="g:${g.gate_id}"${sel}>门${g.gate_id}（${formatGateNameCn(g.kind)}）</option>`);
    }
    for (const g of laterGates) {
      const sel = selected.src === 'gate_output' && selected.idx === g.gate_id ? ' selected' : '';
      parts.push(`<option value="g:${g.gate_id}"${sel}>门${g.gate_id}（${formatGateNameCn(g.kind)} · 回环）</option>`);
    }

    return parts.join('');
  }

  private renderDispatchStatus(): void {
    const statusEl = this.container.querySelector<HTMLElement>('#qin1-dispatch-status');
    if (!statusEl) return;
    statusEl.textContent = this.dispatchMessage;
    statusEl.className = 'qin1-status-line';
    if (this.dispatchStatus === 'VERIFIED') {
      statusEl.style.color = PALETTE.celadon;
    } else if (this.dispatchStatus === 'ERROR') {
      statusEl.style.color = PALETTE.vermilion;
    } else if (this.dispatchStatus === 'ELEVATING' || this.dispatchStatus === 'AWAITING_ACK') {
      statusEl.style.color = PALETTE.goldBright;
    } else {
      statusEl.style.color = PALETTE.textMuted;
    }
  }

  private renderVerificationSummary(): void {
    const grid = this.container.querySelector('#qin1-verification-grid');
    const matchBadge = this.container.querySelector<HTMLElement>('#qin1-match-badge');
    if (!grid || !matchBadge) return;

    const localBits = this.latestEval.valid ? this.latestEval.outputBits.join('') : '--';
    const localVal = this.latestEval.valid ? this.latestEval.outputUnsignedValue.toString() : '--';
    const localMsb =
      this.latestEval.valid && this.latestEval.outputBits.length > 0
        ? `0b${[...this.latestEval.outputBits].reverse().join('')}`
        : '--';

    const srv = this.lastAck?.circuitEval ?? null;
    if (!srv) {
      matchBadge.textContent = this.dispatchStatus === 'AWAITING_ACK' ? '静候中枢回执' : '本案沙盘推演';
      matchBadge.className = 'badge';
      matchBadge.style.borderColor = PALETTE.bronzeDim;
      matchBadge.style.color = PALETTE.textMuted;
      matchBadge.style.background = PALETTE.bgLacquer;
    } else {
      const sameBits = srv.output_bits.join('') === localBits;
      const sameSoldiers = srv.total_soldiers === this.latestEval.totalSoldiers;
      const sameFormation =
        this.lastDispatchedFormationId === null || srv.formation_id === this.lastDispatchedFormationId;
      if (sameFormation && sameBits && sameSoldiers && this.latestEval.valid) {
        matchBadge.textContent = '双验合符 · 毫厘不差';
        matchBadge.className = 'badge badge-stable';
        matchBadge.style.borderColor = PALETTE.jade;
        matchBadge.style.color = PALETTE.celadon;
        matchBadge.style.background = PALETTE.bgLacquer;
      } else if (!sameFormation) {
        matchBadge.textContent = '往次御览旧档';
        matchBadge.className = 'badge badge-brass';
        matchBadge.style.borderColor = PALETTE.gold;
        matchBadge.style.color = PALETTE.goldBright;
        matchBadge.style.background = PALETTE.bgLacquer;
      } else {
        matchBadge.textContent = '推演与中枢有异';
        matchBadge.className = 'badge badge-chaotic';
        matchBadge.style.borderColor = PALETTE.vermilion;
        matchBadge.style.color = PALETTE.textIvory;
        matchBadge.style.background = 'rgba(168,50,38,0.28)';
      }
    }

    grid.innerHTML = `
      <div class="qin1-verify-pane" style="background:#0D0A09;border:1px solid #7A5A2B">
        <div class="qin1-verify-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.2)">本案沙盘推演值</div>
        <div class="qin1-kv"><span>门阵总数</span><span style="color:#EFE6D5">${this.latestEval.gateCount}</span></div>
        <div class="qin1-kv"><span>秦卒编制</span><span style="color:#EFE6D5">${this.latestEval.totalSoldiers}</span></div>
        <div class="qin1-kv"><span>出列旗位（低位序）</span><span style="color:#EFE6D5">［${localBits}］</span></div>
        <div class="qin1-kv"><span>高位序记法</span><span style="color:#B8A88C">${localMsb}</span></div>
        <div class="qin1-kv"><span>无符号算值</span><span style="color:#EBD19B;font-weight:600">${localVal}</span></div>
        <div class="qin1-kv"><span>阵法拓扑</span><span style="color:#B8A88C">${this.latestEval.isSequentialFeedback ? '时序回环' : '无环组合'}</span></div>
      </div>

      <div class="qin1-verify-pane ${srv ? 'qin1-verify-pane-active' : ''}" style="background:#0D0A09;border:1px solid ${srv ? '#C89B54' : '#7A5A2B'}">
        <div class="qin1-verify-title" style="color:#C89B54;border-bottom:1px solid rgba(200,155,84,0.2)">朝歌／咸阳中枢核定真值</div>
        ${
          srv
            ? `
              <div class="qin1-kv"><span>军阵号</span><span style="color:#EFE6D5">${escapeHtml(srv.formation_id)}</span></div>
              <div class="qin1-kv"><span>门阵 ／ 秦卒</span><span style="color:#EFE6D5">${srv.gate_count} ／ ${srv.total_soldiers}</span></div>
              <div class="qin1-kv"><span>出列旗位（低位序）</span><span style="color:#EFE6D5">［${srv.output_bits.join('')}］</span></div>
              <div class="qin1-kv"><span>核定无符号值</span><span style="color:#75B5A4;font-weight:600">${srv.output_unsigned_value}</span></div>
              <div class="qin1-kv"><span>错旗补位人次</span><span style="color:${srv.soldier_faults_corrected > 0 ? '#CC3E30' : '#B8A88C'}">${srv.soldier_faults_corrected}</span></div>
              <div class="qin1-kv"><span>回执号 ／ 律码</span><span style="color:#B8A88C">#${this.lastAck?.clientSeq ?? '--'} ／ ${escapeHtml(this.lastAck?.code ?? '')}</span></div>
            `
            : `<div class="qin1-verify-empty" style="color:#7E6E56">请执上方「执大秦虎符传令 · 呈交秦皇御览」，由朝歌／咸阳权威中枢实算复核。</div>`
        }
      </div>
    `;
  }

  /* ======================================================================
   * High-DPI Canvas Formation Schematic & 轻骑兵驿传总线 Renderer
   * ====================================================================== */

  private drawSchematicCanvas(timeSec: number): void {
    const canvas = this.canvas;
    const ctx = this.ctx;
    if (!canvas || !ctx) return;

    const w = this.canvasCssWidth;
    const h = this.canvasCssHeight;
    const dpr = canvas.width / Math.max(1, w);

    ctx.save();
    ctx.scale(dpr, dpr);

    // 1. Deep Black Lacquer background + Xuan Ink inner plate + gold drafting grid
    ctx.fillStyle = PALETTE.bgLacquer;
    ctx.fillRect(0, 0, w, h);

    ctx.fillStyle = PALETTE.bgXuanInk;
    ctx.fillRect(10, 10, w - 20, h - 20);

    ctx.strokeStyle = PALETTE.gridMinor;
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let x = 28; x < w - 12; x += 24) {
      ctx.moveTo(x + 0.5, 10);
      ctx.lineTo(x + 0.5, h - 10);
    }
    for (let y = 28; y < h - 12; y += 24) {
      ctx.moveTo(10, y + 0.5);
      ctx.lineTo(w - 10, y + 0.5);
    }
    ctx.stroke();

    ctx.strokeStyle = PALETTE.gridMajor;
    ctx.beginPath();
    for (let x = 100; x < w - 12; x += 96) {
      ctx.moveTo(x + 0.5, 10);
      ctx.lineTo(x + 0.5, h - 10);
    }
    for (let y = 100; y < h - 12; y += 96) {
      ctx.moveTo(10, y + 0.5);
      ctx.lineTo(w - 10, y + 0.5);
    }
    ctx.stroke();

    // Double bronze border + 4-corner fretwork (四角回纹角花)
    ctx.strokeStyle = PALETTE.bronzeDim;
    ctx.lineWidth = 1.5;
    ctx.strokeRect(6.5, 6.5, w - 13, h - 13);
    ctx.strokeStyle = PALETTE.gold;
    ctx.lineWidth = 0.85;
    ctx.strokeRect(10.5, 10.5, w - 21, h - 21);
    drawBronzeFretworkCorners(ctx, 6.5, 6.5, w - 13, h - 13, 13);

    // Zone layout measurements
    const padX = Math.max(22, Math.min(32, w * 0.028));
    const headerY = 28;
    const busFooterY = h - 26;
    const workTop = 48;
    const workBottom = busFooterY - 12;
    const workH = Math.max(160, workBottom - workTop);

    const leftColW = Math.min(144, Math.max(100, w * 0.145));
    const rightColW = Math.min(170, Math.max(120, w * 0.175));
    const leftX = padX;
    const rightX = w - padX - rightColW;
    const midLeft = leftX + leftColW + 28;
    const midRight = rightX - 28;
    const midW = Math.max(180, midRight - midLeft);

    // Vertical divider guides
    ctx.strokeStyle = 'rgba(200, 155, 84, 0.25)';
    ctx.setLineDash([4, 4]);
    ctx.beginPath();
    ctx.moveTo(leftX + leftColW + 12, headerY - 6);
    ctx.lineTo(leftX + leftColW + 12, busFooterY - 8);
    ctx.moveTo(rightX - 12, headerY - 6);
    ctx.lineTo(rightX - 12, busFooterY - 8);
    ctx.stroke();
    ctx.setLineDash([]);

    // Zone headers
    ctx.font = `600 10px ${PALETTE.serif}`;
    ctx.fillStyle = PALETTE.gold;
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.fillText('帅台令旗', leftX, headerY);
    ctx.fillText('玄甲旗阵（门阵与秦卒编制）', midLeft, headerY);
    ctx.textAlign = 'right';
    ctx.fillText('虎符出列总成', w - padX, headerY);

    // 2. Primary input command banners (Left column)
    const pinLabels = this.getCurrentPinLabels();
    const inputPorts: Point[] = [];
    const inputStep = workH / PRIMARY_INPUT_COUNT;
    for (let i = 0; i < PRIMARY_INPUT_COUNT; i += 1) {
      const cy = workTop + inputStep * (i + 0.5);
      const val = this.primaryInputs[i];
      const bx = leftX;
      const bw = leftColW;
      const bh = Math.min(48, Math.max(36, inputStep - 12));
      const by = cy - bh / 2;

      ctx.fillStyle = val === 1 ? '#110E0C' : '#1D1712';
      ctx.fillRect(bx, by, bw, bh);
      ctx.strokeStyle = val === 1 ? PALETTE.gold : PALETTE.bronzeDim;
      ctx.lineWidth = val === 1 ? 1.35 : 1;
      ctx.strokeRect(bx + 0.5, by + 0.5, bw - 1, bh - 1);

      this.drawFlagIcon(ctx, bx + 11, cy, 16, val);

      ctx.textAlign = 'left';
      ctx.fillStyle = PALETTE.textIvory;
      ctx.font = `600 10px ${PALETTE.serif}`;
      ctx.fillText(`令${i} · ${pinLabels[i]}`, bx + 34, cy - 6);
      ctx.fillStyle = val === 1 ? PALETTE.goldBright : PALETTE.textMuted;
      ctx.font = `400 8.5px ${PALETTE.serif}`;
      ctx.fillText(val === 1 ? '玄甲黑旗 (阳·1)' : '白羽令旗 (阴·0)', bx + 34, cy + 7);

      inputPorts.push({ x: bx + bw, y: cy });
    }

    // 3. Layout layered gates in Middle Formation Matrix
    const layersCount = Math.max(1, this.latestEval.maxLayer + 1);
    const gatesByLayer: LogicGateSpec[][] = Array.from({ length: layersCount }, () => []);
    for (const g of this.gates) {
      const l = Math.min(layersCount - 1, Math.max(0, this.latestEval.gateLayers.get(g.gate_id) ?? 0));
      gatesByLayer[l].push(g);
    }

    const colSlotW = midW / layersCount;
    const gateBoxW = Math.min(144, Math.max(96, colSlotW - 28));
    const gateLayoutById = new Map<number, GateBoxLayout>();

    for (let l = 0; l < layersCount; l += 1) {
      const colGates = gatesByLayer[l];
      if (colGates.length === 0) continue;
      const cx = midLeft + colSlotW * (l + 0.5);
      const rowStep = workH / colGates.length;
      const boxH = Math.min(64, Math.max(48, rowStep - 12));

      for (let r = 0; r < colGates.length; r += 1) {
        const g = colGates[r];
        const cy = workTop + rowStep * (r + 0.5);
        const gx = cx - gateBoxW / 2;
        const gy = cy - boxH / 2;
        const inPorts: Point[] =
          g.kind === 'NOT'
            ? [{ x: gx, y: cy + 6 }]
            : [
                { x: gx, y: gy + boxH * 0.44 },
                { x: gx, y: gy + boxH * 0.78 },
              ];
        const outPort: Point = { x: gx + gateBoxW, y: gy + boxH * 0.61 };
        const outputBitIndex = this.latestEval.outputGateIds.indexOf(g.gate_id);

        gateLayoutById.set(g.gate_id, {
          gate: g,
          x: gx,
          y: gy,
          w: gateBoxW,
          h: boxH,
          inPorts,
          outPort,
          outputBitIndex,
        });
      }
    }

    // 4. Layout Output Register slots (Right Column)
    const outIds = this.latestEval.outputGateIds;
    const outSlots: { gateId: number; bitIdx: number; port: Point; y: number; h: number }[] = [];
    const registerBlockH = Math.max(100, workH - 72);
    const outCount = Math.max(1, outIds.length);
    const outStep = registerBlockH / outCount;

    for (let i = 0; i < outIds.length; i += 1) {
      const cy = workTop + outStep * (i + 0.5);
      const bh = Math.min(44, Math.max(30, outStep - 8));
      outSlots.push({
        gateId: outIds[i],
        bitIdx: i,
        port: { x: rightX, y: cy },
        y: cy - bh / 2,
        h: bh,
      });
    }

    // 5. Build orthogonal 轻骑兵驿传总线 traces
    const traces: WireTrace[] = [];

    for (const layout of gateLayoutById.values()) {
      const g = layout.gate;
      for (let i = 0; i < g.inputs.length; i += 1) {
        const sig = g.inputs[i];
        const dst = layout.inPorts[i];
        if (!dst) continue;

        if (sig.src === 'primary_input') {
          const src = inputPorts[sig.idx];
          if (!src) continue;
          const val = this.primaryInputs[sig.idx] ?? 0;
          const midX = src.x + Math.min(20, (dst.x - src.x) * 0.35) + (sig.idx % 3) * 4;
          traces.push({
            points: buildManhattan(src, dst, midX),
            signal: val,
            isFeedback: false,
            phaseSeed: (g.gate_id * 1.7 + i * 0.43 + sig.idx * 0.21) % 1,
          });
        } else if (sig.src === 'gate_output') {
          const srcLayout = gateLayoutById.get(sig.idx);
          if (!srcLayout) continue;
          const val = this.latestEval.gateValues.get(sig.idx) ?? 0;
          const isFb = srcLayout.outPort.x >= dst.x - 4;
          if (isFb) {
            const topRailY = workTop - 6 - ((g.gate_id + sig.idx) % 3) * 5;
            traces.push({
              points: [
                srcLayout.outPort,
                { x: srcLayout.outPort.x + 12, y: srcLayout.outPort.y },
                { x: srcLayout.outPort.x + 12, y: topRailY },
                { x: dst.x - 12, y: topRailY },
                { x: dst.x - 12, y: dst.y },
                dst,
              ],
              signal: val,
              isFeedback: true,
              phaseSeed: (g.gate_id * 0.91 + sig.idx * 0.37) % 1,
            });
          } else {
            const midX = (srcLayout.outPort.x + dst.x) * 0.5 + (i - 0.5) * 6;
            traces.push({
              points: buildManhattan(srcLayout.outPort, dst, midX),
              signal: val,
              isFeedback: false,
              phaseSeed: (g.gate_id * 1.13 + sig.idx * 0.29 + i * 0.5) % 1,
            });
          }
        }
      }
    }

    for (const slot of outSlots) {
      const srcLayout = gateLayoutById.get(slot.gateId);
      if (!srcLayout) continue;
      const val = this.latestEval.gateValues.get(slot.gateId) ?? 0;
      const midX = Math.max(srcLayout.outPort.x + 10, rightX - 18 - (slot.bitIdx % 3) * 5);
      traces.push({
        points: buildManhattan(srcLayout.outPort, slot.port, midX),
        signal: val,
        isFeedback: false,
        phaseSeed: (slot.bitIdx * 0.31 + slot.gateId * 0.17) % 1,
      });
    }

    for (const tr of traces) {
      this.drawWireTrace(ctx, tr);
    }

    for (const tr of traces) {
      this.drawCavalryPulse(ctx, tr, timeSec);
    }

    // 6. Draw Gate Formation Units with exact 2 or 3 soldier cells
    for (const layout of gateLayoutById.values()) {
      const g = layout.gate;
      for (let i = 0; i < g.inputs.length; i += 1) {
        const sig = g.inputs[i];
        const dst = layout.inPorts[i];
        if (!dst || sig.src !== 'const_bit') continue;
        const stubX = dst.x - 16;
        ctx.strokeStyle = sig.idx === 1 ? PALETTE.wireOne : PALETTE.wireZero;
        ctx.lineWidth = 1.1;
        ctx.beginPath();
        ctx.moveTo(stubX + 6, dst.y);
        ctx.lineTo(dst.x, dst.y);
        ctx.stroke();
        ctx.fillStyle = sig.idx === 1 ? PALETTE.blackFlag : PALETTE.whiteFlag;
        ctx.fillRect(stubX - 4, dst.y - 5, 10, 10);
        ctx.strokeStyle = sig.idx === 1 ? PALETTE.blackFlagBorder : PALETTE.whiteFlagBorder;
        ctx.lineWidth = 1;
        ctx.strokeRect(stubX - 3.5, dst.y - 4.5, 9, 9);
        ctx.fillStyle = sig.idx === 1 ? PALETTE.blackFlagText : PALETTE.whiteFlagText;
        ctx.font = `700 7px ${PALETTE.serif}`;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'middle';
        ctx.fillText(String(sig.idx & 1), stubX + 1, dst.y + 0.5);
      }
      this.drawGateBox(ctx, layout);
    }

    // 7. Draw Output Register Flags + Summary Plate
    for (const slot of outSlots) {
      const val = this.latestEval.gateValues.get(slot.gateId) ?? 0;
      const bx = rightX;
      const bw = rightColW;
      ctx.fillStyle = PALETTE.bgLacquer;
      ctx.fillRect(bx, slot.y, bw, slot.h);
      ctx.strokeStyle = val === 1 ? PALETTE.gold : PALETTE.bronzeDim;
      ctx.lineWidth = val === 1 ? 1.4 : 1;
      ctx.strokeRect(bx + 0.5, slot.y + 0.5, bw - 1, slot.h - 1);

      const cy = slot.y + slot.h / 2;
      this.drawFlagIcon(ctx, bx + 12, cy, 14, val);

      ctx.textAlign = 'left';
      ctx.fillStyle = PALETTE.textIvory;
      ctx.font = `600 10px ${PALETTE.serif}`;
      ctx.fillText(`出列[${slot.bitIdx}]`, bx + 34, cy - 5);
      ctx.fillStyle = PALETTE.textMuted;
      ctx.font = `400 8.5px ${PALETTE.serif}`;
      const valLabel = val === null ? '悬·高阻' : val === 1 ? '玄甲=1' : '白羽=0';
      ctx.fillText(`源自门${slot.gateId} · ${valLabel}`, bx + 34, cy + 7);
    }

    // Unsigned readout summary plate at bottom-right
    const sumY = workTop + registerBlockH + 8;
    const sumH = Math.max(52, workBottom - sumY);
    ctx.fillStyle = PALETTE.bgLacquer;
    ctx.fillRect(rightX, sumY, rightColW, sumH);
    ctx.strokeStyle = PALETTE.gold;
    ctx.lineWidth = 1;
    ctx.strokeRect(rightX + 0.5, sumY + 0.5, rightColW - 1, sumH - 1);

    ctx.textAlign = 'left';
    ctx.fillStyle = PALETTE.gold;
    ctx.font = `600 8.5px ${PALETTE.serif}`;
    ctx.fillText('无符号算值', rightX + 8, sumY + 12);

    ctx.fillStyle = PALETTE.goldBright;
    ctx.font = `700 18px ${PALETTE.serif}`;
    const valStr = this.latestEval.valid ? this.latestEval.outputUnsignedValue.toString() : '--';
    ctx.fillText(valStr, rightX + 8, sumY + 31);

    ctx.fillStyle = PALETTE.textMuted;
    ctx.font = `400 8.5px ${PALETTE.serif}`;
    const bitsStr = this.latestEval.valid ? `低位［${this.latestEval.outputBits.join('')}］` : '违律';
    ctx.fillText(`${bitsStr} · ${this.latestEval.totalSoldiers}卒`, rightX + 8, sumY + sumH - 10);

    // 8. 轻骑兵驿传总线 footer channel
    ctx.strokeStyle = PALETTE.bronzeDim;
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(padX, busFooterY - 6);
    ctx.lineTo(w - padX, busFooterY - 6);
    ctx.stroke();

    const stride = 28;
    const offset = (timeSec * 22) % stride;
    ctx.fillStyle = PALETTE.gold;
    for (let x = padX + offset; x < w - padX - 8; x += stride) {
      ctx.fillRect(x, busFooterY - 7, 6, 2);
    }

    ctx.fillStyle = PALETTE.textMuted;
    ctx.font = `600 9.5px ${PALETTE.serif}`;
    ctx.textAlign = 'left';
    ctx.fillText('轻骑兵驿传总线 · 旗语飞马递传', padX, busFooterY + 6);
    ctx.textAlign = 'right';
    ctx.fillStyle = PALETTE.textMuted;
    ctx.fillText(
      `秦一号军阵 · ${this.latestEval.gateCount} 门 ／ ${this.latestEval.totalSoldiers} 名秦卒`,
      w - padX,
      busFooterY + 6,
    );

    ctx.restore();
  }

  private drawGateBox(ctx: CanvasRenderingContext2D, layout: GateBoxLayout): void {
    const { gate, x, y, w, h, outputBitIndex } = layout;
    const isOut = outputBitIndex >= 0;
    const outVal = this.latestEval.gateValues.get(gate.gate_id) ?? 0;

    ctx.fillStyle = PALETTE.bgLacquer;
    ctx.fillRect(x, y, w, h);

    const headH = 17;
    ctx.fillStyle = isOut ? 'rgba(168, 50, 38, 0.24)' : PALETTE.bgHeader;
    ctx.fillRect(x, y, w, headH);

    ctx.strokeStyle = isOut ? PALETTE.gold : PALETTE.bronzeDim;
    ctx.lineWidth = isOut ? 1.4 : 1;
    ctx.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);

    if (isOut) {
      ctx.strokeStyle = 'rgba(200, 155, 84, 0.38)';
      ctx.lineWidth = 1;
      ctx.strokeRect(x - 2.5, y - 2.5, w + 5, h + 5);
    }

    ctx.textBaseline = 'middle';
    ctx.textAlign = 'left';
    ctx.font = `600 9.5px ${PALETTE.serif}`;
    ctx.fillStyle = isOut ? PALETTE.goldBright : PALETTE.textIvory;
    ctx.fillText(`门${gate.gate_id} ${formatGateNameCn(gate.kind)}`, x + 5, y + headH / 2 + 0.5);

    ctx.textAlign = 'right';
    ctx.fillStyle = PALETTE.textMuted;
    ctx.font = `400 8px ${PALETTE.serif}`;
    const tag = isOut ? `出${outputBitIndex}·${formatSoldierBadgeCn(gate.kind)}` : formatSoldierBadgeCn(gate.kind);
    ctx.fillText(tag, x + w - 5, y + headH / 2 + 0.5);

    const bodyTop = y + headH + 2;
    const bodyH = h - headH - 4;
    const soldierInVals: TriStateVal[] = gate.inputs.map((sig) => this.resolveDisplaySignal(sig));

    if (gate.kind === 'NOT') {
      this.drawSoldierCell(ctx, x + 8, bodyTop + bodyH * 0.5, soldierInVals[0], '入');
      this.drawTinyArrow(ctx, x + 28, bodyTop + bodyH * 0.5, x + w - 30, bodyTop + bodyH * 0.5, outVal);
      this.drawSoldierCell(ctx, x + w - 20, bodyTop + bodyH * 0.5, outVal, '出');
    } else {
      this.drawSoldierCell(ctx, x + 8, bodyTop + bodyH * 0.28, soldierInVals[0], '甲');
      this.drawSoldierCell(
        ctx,
        x + 8,
        bodyTop + bodyH * 0.74,
        soldierInVals[1] ?? 0,
        gate.kind === 'TRI_STATE' ? '使' : '乙',
      );

      ctx.strokeStyle = 'rgba(200, 155, 84, 0.36)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(x + 26, bodyTop + bodyH * 0.28);
      ctx.lineTo(x + w * 0.52, bodyTop + bodyH * 0.51);
      ctx.moveTo(x + 26, bodyTop + bodyH * 0.74);
      ctx.lineTo(x + w * 0.52, bodyTop + bodyH * 0.51);
      ctx.lineTo(x + w - 24, bodyTop + bodyH * 0.51);
      ctx.stroke();

      this.drawSoldierCell(ctx, x + w - 20, bodyTop + bodyH * 0.51, outVal, '出');
    }
  }

  private drawSoldierCell(
    ctx: CanvasRenderingContext2D,
    leftX: number,
    cy: number,
    val: TriStateVal,
    label: string,
  ): void {
    const size = 12.5;
    const fy = cy - size / 2;

    // Soldier helmet dot
    ctx.fillStyle = PALETTE.gold;
    ctx.beginPath();
    ctx.arc(leftX + 2, cy, 2, 0, Math.PI * 2);
    ctx.fill();

    const fx = leftX + 6;
    if (val === null) {
      ctx.fillStyle = 'rgba(126, 110, 86, 0.22)';
      ctx.fillRect(fx, fy, size, size);
      ctx.strokeStyle = PALETTE.textMuted;
      ctx.setLineDash([2, 2]);
      ctx.lineWidth = 1;
      ctx.strokeRect(fx + 0.5, fy + 0.5, size - 1, size - 1);
      ctx.setLineDash([]);
      ctx.fillStyle = PALETTE.textMuted;
      ctx.font = `700 8px ${PALETTE.serif}`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('悬', fx + size / 2, cy + 0.5);
    } else if (val === 1) {
      ctx.fillStyle = PALETTE.blackFlag;
      ctx.fillRect(fx, fy, size, size);
      ctx.strokeStyle = PALETTE.blackFlagBorder;
      ctx.lineWidth = 1.25;
      ctx.strokeRect(fx + 0.5, fy + 0.5, size - 1, size - 1);
      // Tiny vermilion seal dot
      ctx.fillStyle = PALETTE.cinnabar;
      ctx.fillRect(fx + size - 3, fy + 1, 2, 2);
      ctx.fillStyle = PALETTE.blackFlagText;
      ctx.font = `700 8px ${PALETTE.serif}`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('1', fx + size / 2, cy + 0.5);
    } else {
      ctx.fillStyle = PALETTE.whiteFlag;
      ctx.fillRect(fx, fy, size, size);
      ctx.strokeStyle = PALETTE.whiteFlagBorder;
      ctx.lineWidth = 1;
      ctx.strokeRect(fx + 0.5, fy + 0.5, size - 1, size - 1);
      ctx.fillStyle = PALETTE.whiteFlagText;
      ctx.font = `700 8px ${PALETTE.serif}`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('0', fx + size / 2, cy + 0.5);
    }

    if (label === '使') {
      ctx.fillStyle = PALETTE.gold;
      ctx.font = `500 7.5px ${PALETTE.serif}`;
      ctx.textAlign = 'left';
      ctx.fillText('使', fx + size + 3, cy + 0.5);
    }
  }

  private drawTinyArrow(
    ctx: CanvasRenderingContext2D,
    x1: number,
    y1: number,
    x2: number,
    y2: number,
    val: TriStateVal,
  ): void {
    ctx.strokeStyle = val === 1 ? PALETTE.wireOne : PALETTE.wireZero;
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(x1, y1);
    ctx.lineTo(x2, y2);
    ctx.moveTo(x2 - 4, y2 - 3);
    ctx.lineTo(x2, y2);
    ctx.lineTo(x2 - 4, y2 + 3);
    ctx.stroke();
  }

  private drawFlagIcon(
    ctx: CanvasRenderingContext2D,
    x: number,
    cy: number,
    size: number,
    val: TriStateVal,
  ): void {
    const top = cy - size / 2;
    ctx.strokeStyle = PALETTE.gold;
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.moveTo(x, top - 3);
    ctx.lineTo(x, top + size + 4);
    ctx.stroke();

    const fx = x + 2;
    if (val === null) {
      ctx.fillStyle = 'rgba(126, 110, 86, 0.25)';
      ctx.fillRect(fx, top, size, size);
      ctx.strokeStyle = PALETTE.textMuted;
      ctx.setLineDash([2, 2]);
      ctx.strokeRect(fx + 0.5, top + 0.5, size - 1, size - 1);
      ctx.setLineDash([]);
      ctx.fillStyle = PALETTE.textIvory;
      ctx.font = `700 8.5px ${PALETTE.serif}`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('悬', fx + size / 2, cy + 0.5);
    } else if (val === 1) {
      ctx.fillStyle = PALETTE.blackFlag;
      ctx.fillRect(fx, top, size, size);
      ctx.strokeStyle = PALETTE.blackFlagBorder;
      ctx.lineWidth = 1.4;
      ctx.strokeRect(fx + 0.5, top + 0.5, size - 1, size - 1);
      // Cinnabar seal stamp accent on black flag
      ctx.fillStyle = PALETTE.cinnabar;
      ctx.fillRect(fx + size - 3.5, top + 1.5, 2.2, 2.2);
      ctx.fillStyle = PALETTE.blackFlagText;
      ctx.font = `700 9px ${PALETTE.serif}`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('1', fx + size / 2, cy + 0.5);
    } else {
      ctx.fillStyle = PALETTE.whiteFlag;
      ctx.fillRect(fx, top, size, size);
      ctx.strokeStyle = PALETTE.whiteFlagBorder;
      ctx.lineWidth = 1;
      ctx.strokeRect(fx + 0.5, top + 0.5, size - 1, size - 1);
      ctx.fillStyle = PALETTE.whiteFlagText;
      ctx.font = `700 9px ${PALETTE.serif}`;
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('0', fx + size / 2, cy + 0.5);
    }
  }

  private drawWireTrace(ctx: CanvasRenderingContext2D, tr: WireTrace): void {
    if (tr.points.length < 2) return;
    ctx.beginPath();
    ctx.moveTo(tr.points[0].x, tr.points[0].y);
    for (let i = 1; i < tr.points.length; i += 1) {
      ctx.lineTo(tr.points[i].x, tr.points[i].y);
    }
    if (tr.isFeedback) {
      ctx.strokeStyle = PALETTE.vermilion;
      ctx.setLineDash([4, 3]);
      ctx.lineWidth = 1.3;
    } else if (tr.signal === null) {
      ctx.strokeStyle = PALETTE.wireHiZ;
      ctx.setLineDash([2, 3]);
      ctx.lineWidth = 1;
    } else if (tr.signal === 1) {
      ctx.strokeStyle = 'rgba(200, 155, 84, 0.82)';
      ctx.setLineDash([]);
      ctx.lineWidth = 1.65;
    } else {
      ctx.strokeStyle = 'rgba(239, 230, 213, 0.36)';
      ctx.setLineDash([]);
      ctx.lineWidth = 1.15;
    }
    ctx.stroke();
    ctx.setLineDash([]);
  }

  private drawCavalryPulse(
    ctx: CanvasRenderingContext2D,
    tr: WireTrace,
    timeSec: number,
  ): void {
    if (tr.points.length < 2 || tr.signal === null) return;
    const speed = tr.signal === 1 ? 0.52 : 0.28;
    const t = (timeSec * speed + tr.phaseSeed) % 1;
    const pt = samplePolyline(tr.points, t);

    const ptTrail = samplePolyline(tr.points, (t + 0.96) % 1);
    ctx.fillStyle = tr.isFeedback
      ? 'rgba(204, 62, 48, 0.45)'
      : tr.signal === 1
        ? 'rgba(200, 155, 84, 0.45)'
        : 'rgba(239, 230, 213, 0.24)';
    ctx.beginPath();
    ctx.arc(ptTrail.x, ptTrail.y, 1.8, 0, Math.PI * 2);
    ctx.fill();

    const r = tr.signal === 1 ? 3.4 : 2.4;
    ctx.fillStyle = tr.isFeedback
      ? PALETTE.vermilion
      : tr.signal === 1
        ? PALETTE.goldBright
        : PALETTE.whiteFlag;
    ctx.beginPath();
    ctx.moveTo(pt.x, pt.y - r);
    ctx.lineTo(pt.x + r, pt.y);
    ctx.lineTo(pt.x, pt.y + r);
    ctx.lineTo(pt.x - r, pt.y);
    ctx.closePath();
    ctx.fill();
  }

  private resolveDisplaySignal(sig: SignalRef): TriStateVal {
    if (sig.src === 'primary_input') {
      return (this.primaryInputs[sig.idx] ?? 0) as BinaryBit;
    }
    if (sig.src === 'const_bit') {
      return (sig.idx & 1) as BinaryBit;
    }
    return this.latestEval.gateValues.get(sig.idx) ?? 0;
  }
}

function drawBronzeFretworkCorners(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  size: number,
): void {
  const s = size;
  const i = Math.max(4, Math.round(size * 0.45));
  const corners: Array<{ ox: number; oy: number; dx: number; dy: number }> = [
    { ox: x, oy: y, dx: 1, dy: 1 },
    { ox: x + w, oy: y, dx: -1, dy: 1 },
    { ox: x + w, oy: y + h, dx: -1, dy: -1 },
    { ox: x, oy: y + h, dx: 1, dy: -1 },
  ];

  ctx.save();
  ctx.strokeStyle = PALETTE.gold;
  ctx.lineWidth = 1.4;
  for (const c of corners) {
    ctx.beginPath();
    ctx.moveTo(c.ox + c.dx * s, c.oy);
    ctx.lineTo(c.ox, c.oy);
    ctx.lineTo(c.ox, c.oy + c.dy * s);
    ctx.moveTo(c.ox + c.dx * i, c.oy + c.dy * i);
    ctx.lineTo(c.ox + c.dx * s, c.oy + c.dy * i);
    ctx.lineTo(c.ox + c.dx * s, c.oy + c.dy * (i + 4));
    ctx.moveTo(c.ox + c.dx * i, c.oy + c.dy * i);
    ctx.lineTo(c.ox + c.dx * i, c.oy + c.dy * s);
    ctx.lineTo(c.ox + c.dx * (i + 4), c.oy + c.dy * s);
    ctx.stroke();

    ctx.fillStyle = PALETTE.cinnabar;
    ctx.fillRect(
      c.ox + (c.dx > 0 ? 1 : -3.5),
      c.oy + (c.dy > 0 ? 1 : -3.5),
      2.5,
      2.5,
    );
  }
  ctx.restore();
}

function parseSignalOption(encoded: string): SignalRef | null {
  const [prefix, rawIdx] = encoded.split(':');
  const idx = Number(rawIdx);
  if (!Number.isInteger(idx) || idx < 0) return null;
  if (prefix === 'pi') return { src: 'primary_input', idx };
  if (prefix === 'c') return { src: 'const_bit', idx: idx & 1 };
  if (prefix === 'g') return { src: 'gate_output', idx };
  return null;
}

function buildManhattan(src: Point, dst: Point, midX: number): Point[] {
  return [
    src,
    { x: midX, y: src.y },
    { x: midX, y: dst.y },
    dst,
  ];
}

function samplePolyline(points: readonly Point[], tNorm: number): Point {
  let total = 0;
  const segLens: number[] = [];
  for (let i = 1; i < points.length; i += 1) {
    const len = Math.hypot(points[i].x - points[i - 1].x, points[i].y - points[i - 1].y);
    segLens.push(len);
    total += len;
  }
  if (total <= 0.001) return points[0];
  let dist = Math.max(0, Math.min(1, tNorm)) * total;
  for (let i = 0; i < segLens.length; i += 1) {
    const seg = segLens[i];
    if (dist <= seg || i === segLens.length - 1) {
      const f = seg > 0.0001 ? dist / seg : 0;
      return {
        x: points[i].x + (points[i + 1].x - points[i].x) * f,
        y: points[i].y + (points[i + 1].y - points[i].y) * f,
      };
    }
    dist -= seg;
  }
  return points[points.length - 1];
}
