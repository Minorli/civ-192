/**
 * Civilization No. 192 (civ-192) — Qin-1 (秦一号) Interactive Circuit Workbench
 *
 * Strictly follows Chapter 18 Von Neumann human-formation specifications
 * (`white flag = 0`, `black flag = 1`) and `server/crates/epoch-engine/src/qin_computer.rs`:
 * - NOT = 2 soldiers (1 input observer, 1 inverted output flagger)
 * - AND, OR, NAND, NOR, XOR, XNOR, TRI_STATE = 3 soldiers each
 * - Strict 0-emoji editorial hard-sci-fi astronomy typography.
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
  bgSlate: '#070A10',
  bgPanel: '#0E131D',
  bgHeader: '#141B29',
  gridMinor: 'rgba(37, 46, 63, 0.28)',
  gridMajor: 'rgba(140, 106, 61, 0.14)',
  borderHair: '#252E3F',
  borderStrong: '#334057',
  brass: '#C49A5B',
  brassDim: '#8C6A3D',
  textPrimary: '#D8E0EC',
  textMuted: '#7E8B9F',
  textDim: '#536074',
  whiteFlag: '#E6ECF5',
  whiteFlagBorder: '#8D9EB5',
  whiteFlagText: '#0B0E14',
  blackFlag: '#0B0E14',
  blackFlagBorder: '#C49A5B',
  blackFlagText: '#E8C587',
  wireZero: '#8FA3BC',
  wireOne: '#C49A5B',
  wireHiZ: '#536074',
  alert: '#B84A39',
  ok: '#6FBF9D',
};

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

/** Canonical Qin-1 blueprint catalog (all verified against exact gate/soldier math). */
export const QIN1_BLUEPRINTS: Qin1Blueprint[] = [
  {
    id: 'half-adder',
    label: 'HALF ADDER (2 GATES / 6 SOLDIERS)',
    shortLabel: 'HALF ADDER (2G / 6S)',
    description: 'SUM = A XOR B, CARRY = A AND B. Canonical entry demonstration for Qin-1 formation.',
    pinLabels: ['A', 'B', 'SPARE', 'SPARE'],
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
    label: '1-BIT FULL ADDER (5 GATES / 15 SOLDIERS)',
    shortLabel: 'FULL ADDER (5G / 15S)',
    description: 'IN[0]=A, IN[1]=B, IN[2]=Cin -> [SUM, Cout] LSB-first output register.',
    pinLabels: ['A', 'B', 'Cin', 'SPARE'],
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
    label: '2-BIT ORBITAL DELTA ADDER (10 GATES / 30 SOLDIERS)',
    shortLabel: '2-BIT ADDER (10G / 30S)',
    description:
      'Cascaded dual full-adder adding [A0, A1] + [B0, B1] -> 3-bit output [S0, S1, Cout].',
    pinLabels: ['A0', 'A1', 'B0', 'B1'],
    defaultInputs: [1, 1, 1, 0],
    gates: [
      // Bit 0 full-adder stage (Cin = White Flag 0)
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
      // Bit 1 full-adder stage (ripple carry from G4)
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
    label: 'SOLAR INVERSION & PARITY ALARM (4 GATES / 10 SOLDIERS)',
    shortLabel: 'PARITY ALARM (4G / 10S)',
    description:
      'Mixes two 2-soldier NOT gates with 3-soldier XOR and NAND gates to flag anomalous solar parity.',
    pinLabels: ['SUN0', 'SUN1', 'MUTE', 'SPARE'],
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
    return emptyResult('Netlist must contain at least one logic gate.');
  }
  if (evalCycles < 1 || evalCycles > 10_000) {
    return emptyResult(`eval_cycles must be in 1..=10000 (got ${evalCycles}).`);
  }

  const gateIndexById = new Map<number, number>();
  let totalSoldiers = 0;
  const outputIndices: number[] = [];

  for (let i = 0; i < gates.length; i += 1) {
    const gate = gates[i];
    if (gateIndexById.has(gate.gate_id)) {
      return emptyResult(`Duplicate gate_id ${gate.gate_id}.`);
    }
    gateIndexById.set(gate.gate_id, i);
    const req = expectedArity(gate.kind);
    if (gate.inputs.length !== req) {
      return emptyResult(
        `Gate G${gate.gate_id} (${gate.kind}) requires exactly ${req} input(s), got ${gate.inputs.length}.`,
      );
    }
    totalSoldiers += gateSoldierCount(gate.kind);
    if (gate.is_output) {
      outputIndices.push(i);
    }
  }

  if (outputIndices.length === 0) {
    return emptyResult('Mark at least one gate with OUT (is_output = true).');
  }

  const inDegree = new Array<number>(gates.length).fill(0);
  const dependents: number[][] = Array.from({ length: gates.length }, () => []);

  for (let i = 0; i < gates.length; i += 1) {
    const gate = gates[i];
    for (const sig of gate.inputs) {
      if (sig.src === 'primary_input') {
        if (sig.idx < 0 || sig.idx >= primaryInputs.length) {
          return emptyResult(
            `Gate G${gate.gate_id} references out-of-range IN[${sig.idx}].`,
          );
        }
      } else if (sig.src === 'gate_output') {
        const srcIdx = gateIndexById.get(sig.idx);
        if (srcIdx === undefined) {
          return emptyResult(
            `Gate G${gate.gate_id} references unknown GateOutput(G${sig.idx}).`,
          );
        }
        dependents[srcIdx].push(i);
        inDegree[i] += 1;
      } else if (sig.src === 'const_bit') {
        if (sig.idx !== 0 && sig.idx !== 1) {
          return emptyResult(`Gate G${gate.gate_id} has invalid ConstBit(${sig.idx}).`);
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

  // Assign sensible fallback layers for any nodes participating in feedback cycles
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
  outputBitIndex: number; // -1 if not output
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
  private dispatchMessage = 'Ready to transmit circuit netlist over binary /ws.';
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
    this.dispatchMessage = `Elevated to SETTLEMENT_OPERATOR. Dispatched TX #${seq} — awaiting server ACK...`;
    this.renderDispatchStatus();
  }

  /** Called by `main.ts` if elevation fails or link disconnects before flush. */
  public notifyDispatchAborted(reason: string): void {
    this.pendingSeq = null;
    this.dispatchStatus = 'ERROR';
    this.dispatchMessage = reason;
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
      this.dispatchMessage = `Server ACK #${ack.clientSeq} [${ack.code}]: ${ack.message}`;
    } else {
      this.dispatchStatus = 'ERROR';
      this.dispatchMessage = `Server REJECTED #${ack.clientSeq} [${ack.code}]: ${ack.message}`;
    }
    this.renderDispatchStatus();
    this.renderVerificationSummary();
    return matchesPending || isCircuitAck;
  }

  /** Called every animation frame by `main.ts` to animate Light Cavalry bus pulses. */
  public renderFrame(timeSec: number): void {
    this.drawSchematicCanvas(timeSec);
  }

  private getCurrentPinLabels(): [string, string, string, string] {
    const bp = QIN1_BLUEPRINTS.find((b) => b.id === this.activeBlueprintId);
    if (bp) return bp.pinLabels;
    return ['IN[0]', 'IN[1]', 'IN[2]', 'IN[3]'];
  }

  private recompute(): void {
    this.latestEval = evaluateQin1Local(this.primaryInputs, this.gates, this.evalCycles);
  }

  private mountDom(): void {
    const blueprintButtons = QIN1_BLUEPRINTS.map(
      (bp) =>
        `<button class="btn qin1-bp-btn" data-bp="${escapeHtml(bp.id)}" type="button" title="${escapeHtml(bp.description)}">${escapeHtml(bp.label)}</button>`,
    ).join('');

    const kindOptions = ALL_GATE_KINDS.map(
      (k) =>
        `<option value="${k}"${k === this.newGateKind ? ' selected' : ''}>${k} (${gateSoldierCount(k)}S)</option>`,
    ).join('');

    this.container.innerHTML = `
      <div class="panel-header">
        <span class="panel-title">06 // Qin-1 Human-Formation Circuit Workbench</span>
        <div class="qin1-header-meta">
          <span class="panel-meta">WHITE FLAG = 0 // BLACK FLAG = 1 // NOT = 2 SOLDIERS, OTHERS = 3</span>
          <span id="qin1-eval-badge" class="badge badge-brass">5G // 15 SOLDIERS</span>
        </div>
      </div>

      <div class="panel-body qin1-body">
        <div class="qin1-toolbar">
          <div class="qin1-toolbar-group">
            <span class="kpi-label">Canonical Blueprints</span>
            <div class="qin1-bp-row" id="qin1-blueprints">
              ${blueprintButtons}
            </div>
          </div>
        </div>

        <div class="qin1-controls-grid">
          <div class="qin1-card">
            <div class="decree-card-title">
              <span>PRIMARY INPUT COMMAND BANNERS (IN[0..3])</span>
              <span id="qin1-bp-desc" class="tag-muted"></span>
            </div>
            <div id="qin1-input-flags" class="qin1-flag-strip"></div>
          </div>

          <div class="qin1-card qin1-dispatch-card">
            <div class="decree-card-title">
              <span>AUTHORITATIVE SERVER EXECUTION</span>
              <span class="tabular" id="qin1-cycles-readout">EVAL CYCLES: 1</span>
            </div>
            <div class="row qin1-dispatch-row">
              <label class="kpi-label" for="qin1-formation-name">Formation</label>
              <input id="qin1-formation-name" class="input row-grow" type="text" maxlength="48" value="${escapeHtml(this.formationName)}" />
              <label class="kpi-label" for="qin1-eval-cycles">Cycles</label>
              <select id="qin1-eval-cycles" class="select qin1-cycles-select">
                <option value="1" selected>1</option>
                <option value="4">4</option>
                <option value="16">16</option>
                <option value="120">120</option>
              </select>
            </div>
            <div class="row qin1-dispatch-actions">
              <button id="qin1-btn-dispatch" class="btn btn-brass qin1-dispatch-btn" type="button">[ DISPATCH TO QIN-1 SERVER ENGINE ]</button>
            </div>
            <div id="qin1-dispatch-status" class="qin1-status-line">Ready.</div>
          </div>
        </div>

        <div class="qin1-canvas-frame">
          <div class="qin1-canvas-head">
            <span class="panel-meta">SCHEMATIC // HUMAN FORMATION MATRIX &amp; LIGHT CAVALRY SYSTEM BUS</span>
            <span id="qin1-canvas-meta" class="panel-meta">DAG COMBINATIONAL</span>
          </div>
          <canvas id="qin1-canvas" class="qin1-canvas"></canvas>
          <div class="qin1-canvas-legend">
            <span class="qin1-legend-item"><span class="qin1-swatch qin1-swatch-white"></span>0 = WHITE FLAG</span>
            <span class="qin1-legend-item"><span class="qin1-swatch qin1-swatch-black"></span>1 = BLACK FLAG</span>
            <span class="qin1-legend-item"><span class="qin1-swatch qin1-swatch-hiz"></span>Hi-Z = TRI-STATE</span>
            <span class="qin1-legend-item"><span class="qin1-swatch qin1-swatch-fb"></span>FEEDBACK LOOP</span>
            <span class="qin1-legend-right">NOTE: RESERVE TROOPS REPLACE EXHAUSTED FLAG-SOLDIERS AUTOMATICALLY</span>
          </div>
        </div>

        <div class="qin1-lower-grid">
          <div class="qin1-card">
            <div class="decree-card-title">
              <span>CUSTOM GATE COMPOSER</span>
              <div class="row">
                <select id="qin1-new-kind" class="select qin1-add-select">${kindOptions}</select>
                <button id="qin1-btn-add-gate" class="btn btn-brass" type="button">+ ADD GATE</button>
              </div>
            </div>
            <div class="table-wrap qin1-composer-wrap">
              <table class="tech-table qin1-composer-table">
                <thead>
                  <tr>
                    <th>ID</th>
                    <th>Gate Type</th>
                    <th>Input A</th>
                    <th>Input B / En</th>
                    <th>Flag</th>
                    <th>Output</th>
                    <th>Edit</th>
                  </tr>
                </thead>
                <tbody id="qin1-gates-tbody"></tbody>
              </table>
            </div>
            <div id="qin1-validation-bar" class="qin1-validation-ok">NETLIST VALID</div>
          </div>

          <div class="qin1-card">
            <div class="decree-card-title">
              <span>LOCAL EVALUATION VS SERVER COMMAND_ACK</span>
              <span id="qin1-match-badge" class="badge">AWAITING RUN</span>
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
    return Math.max(320, Math.min(580, 96 + maxRows * 74));
  }

  private bindEvents(): void {
    // Blueprint presets
    this.container.querySelectorAll<HTMLButtonElement>('.qin1-bp-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        const bpId = btn.dataset.bp;
        if (bpId) this.loadBlueprint(bpId);
      });
    });

    // Formation ID input
    const nameInput = this.container.querySelector<HTMLInputElement>('#qin1-formation-name');
    nameInput?.addEventListener('input', () => {
      this.formationName = nameInput.value;
    });

    // Eval cycles selector
    const cyclesSel = this.container.querySelector<HTMLSelectElement>('#qin1-eval-cycles');
    cyclesSel?.addEventListener('change', () => {
      this.evalCycles = Math.max(1, Math.min(10_000, Number(cyclesSel.value) || 1));
      const readout = this.container.querySelector('#qin1-cycles-readout');
      if (readout) readout.textContent = `EVAL CYCLES: ${this.evalCycles}`;
      this.recompute();
      this.renderEvalHeaders();
      this.renderGateComposer();
      this.renderVerificationSummary();
    });

    // Add gate
    const newKindSel = this.container.querySelector<HTMLSelectElement>('#qin1-new-kind');
    newKindSel?.addEventListener('change', () => {
      this.newGateKind = newKindSel.value as LogicGateKind;
    });

    this.container.querySelector('#qin1-btn-add-gate')?.addEventListener('click', () => {
      this.addGate(this.newGateKind);
    });

    // Dispatch button
    this.container.querySelector('#qin1-btn-dispatch')?.addEventListener('click', () => {
      this.dispatchCurrentCircuit();
    });

    // Delegated primary input flag toggles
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

    // Delegated gate composer changes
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
    // Clean dangling references to removed gate ID so netlist stays editable.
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
      this.dispatchMessage = `Cannot dispatch invalid netlist: ${this.latestEval.error}`;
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
      this.dispatchMessage = `Transmitted TX #${outcome.seq} (${formationId}, ${this.latestEval.totalSoldiers} soldiers) — awaiting server ACK...`;
    } else if (outcome.status === 'ELEVATING') {
      this.pendingSeq = null;
      this.dispatchStatus = 'ELEVATING';
      this.dispatchMessage =
        'Auto-elevating session role from OBSERVATORY_WATCHER to SETTLEMENT_OPERATOR...';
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
      btn.classList.toggle('qin1-bp-active', btn.dataset.bp === this.activeBlueprintId);
    });
    const descEl = this.container.querySelector('#qin1-bp-desc');
    if (descEl) {
      const bp = QIN1_BLUEPRINTS.find((b) => b.id === this.activeBlueprintId);
      descEl.textContent = bp ? bp.description : 'Custom user-composed gate netlist.';
    }
  }

  private renderPrimaryInputs(): void {
    const host = this.container.querySelector('#qin1-input-flags');
    if (!host) return;
    const pinLabels = this.getCurrentPinLabels();
    host.innerHTML = this.primaryInputs
      .map((bit, idx) => {
        const isBlack = bit === 1;
        return `
          <button class="qin1-flag-btn ${isBlack ? 'qin1-flag-btn-black' : 'qin1-flag-btn-white'}" data-pi-idx="${idx}" type="button">
            <span class="qin1-flag-pole">
              <span class="qin1-flag-cloth ${isBlack ? 'is-black' : 'is-white'}">${bit}</span>
            </span>
            <span class="qin1-flag-meta">
              <span class="qin1-flag-pin">IN[${idx}] // ${escapeHtml(pinLabels[idx])}</span>
              <span class="qin1-flag-name">${isBlack ? 'BLACK FLAG (1)' : 'WHITE FLAG (0)'}</span>
            </span>
          </button>
        `;
      })
      .join('');
  }

  private renderEvalHeaders(): void {
    const badge = this.container.querySelector('#qin1-eval-badge');
    if (badge) {
      badge.textContent = `${this.latestEval.gateCount}G // ${this.latestEval.totalSoldiers} SOLDIERS`;
      badge.className = `badge ${this.latestEval.valid ? 'badge-brass' : 'badge-alert'}`;
    }
    const meta = this.container.querySelector('#qin1-canvas-meta');
    if (meta) {
      if (!this.latestEval.valid) {
        meta.textContent = 'INVALID NETLIST';
      } else if (this.latestEval.isSequentialFeedback) {
        meta.textContent = `SEQUENTIAL FEEDBACK // ${this.evalCycles} CYCLE(S)`;
      } else {
        meta.textContent = `DAG COMBINATIONAL // ${this.latestEval.maxLayer + 1} LAYER(S) // ${this.evalCycles} CYCLE(S)`;
      }
    }
    const valBar = this.container.querySelector('#qin1-validation-bar');
    if (valBar) {
      if (this.latestEval.valid) {
        valBar.className = 'qin1-validation-ok';
        const bits = this.latestEval.outputBits.join('');
        valBar.textContent = `LOCAL VALID // ${this.latestEval.gateCount} GATES, ${this.latestEval.totalSoldiers} SOLDIERS // OUT=[${bits}] (LSB-FIRST) = ${this.latestEval.outputUnsignedValue.toString()}`;
      } else {
        valBar.className = 'qin1-validation-err';
        valBar.textContent = `VALIDATION ERROR // ${this.latestEval.error ?? 'Unknown error'}`;
      }
    }
  }

  private renderGateComposer(): void {
    const tbody = this.container.querySelector('#qin1-gates-tbody');
    if (!tbody) return;

    if (this.gates.length === 0) {
      tbody.innerHTML = `<tr><td colspan="7" class="tag-muted" style="text-align:center;padding:12px">No gates in formation. Use + ADD GATE or pick a canonical blueprint.</td></tr>`;
      return;
    }

    tbody.innerHTML = this.gates
      .map((gate, idx) => {
        const val = this.latestEval.gateValues.get(gate.gate_id);
        const flagPill =
          val === undefined
            ? '<span class="qin1-pill-hiz">--</span>'
            : val === null
              ? '<span class="qin1-pill-hiz">Hi-Z</span>'
              : val === 1
                ? '<span class="qin1-pill-black">1 BLK</span>'
                : '<span class="qin1-pill-white">0 WHT</span>';

        const outPos = this.latestEval.outputGateIds.indexOf(gate.gate_id);
        const outBtnLabel = gate.is_output && outPos >= 0 ? `OUT[${outPos}]` : gate.is_output ? 'OUT' : 'INT';

        const kindOpts = ALL_GATE_KINDS.map(
          (k) =>
            `<option value="${k}"${k === gate.kind ? ' selected' : ''}>${k} (${gateSoldierCount(k)}S)</option>`,
        ).join('');

        const inp0Html = `<select class="select qin1-cell-select" data-gate-idx="${idx}" data-role="inp0">${this.buildSignalOptions(gate.inputs[0], gate.gate_id)}</select>`;
        const inp1Html =
          gate.kind === 'NOT'
            ? '<span class="tag-muted">N/A (2S)</span>'
            : `<select class="select qin1-cell-select" data-gate-idx="${idx}" data-role="inp1">${this.buildSignalOptions(gate.inputs[1] ?? { src: 'const_bit', idx: 0 }, gate.gate_id)}</select>`;

        return `
          <tr>
            <td class="tag-solar">G${gate.gate_id}</td>
            <td><select class="select qin1-cell-select" data-gate-idx="${idx}" data-role="kind">${kindOpts}</select></td>
            <td>${inp0Html}</td>
            <td>${inp1Html}</td>
            <td>${flagPill}</td>
            <td>
              <button class="btn qin1-mini-btn ${gate.is_output ? 'btn-brass' : ''}" data-gate-idx="${idx}" data-action="toggle-out" type="button">${outBtnLabel}</button>
            </td>
            <td>
              <button class="btn btn-danger qin1-mini-btn" data-gate-idx="${idx}" data-action="delete" type="button">DEL</button>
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
        `<option value="pi:${i}"${sel}>IN[${i}] (${escapeHtml(pinLabels[i])})</option>`,
      );
    }

    parts.push(
      `<option value="c:0"${selected.src === 'const_bit' && selected.idx === 0 ? ' selected' : ''}>CONST 0 (WHITE)</option>`,
    );
    parts.push(
      `<option value="c:1"${selected.src === 'const_bit' && selected.idx === 1 ? ' selected' : ''}>CONST 1 (BLACK)</option>`,
    );

    const priorGates = this.gates.filter((g) => g.gate_id < currentGateId);
    const laterGates = this.gates.filter((g) => g.gate_id > currentGateId);

    for (const g of priorGates) {
      const sel = selected.src === 'gate_output' && selected.idx === g.gate_id ? ' selected' : '';
      parts.push(`<option value="g:${g.gate_id}"${sel}>G${g.gate_id} (${g.kind})</option>`);
    }
    for (const g of laterGates) {
      const sel = selected.src === 'gate_output' && selected.idx === g.gate_id ? ' selected' : '';
      parts.push(`<option value="g:${g.gate_id}"${sel}>G${g.gate_id} (${g.kind}) [FB]</option>`);
    }

    return parts.join('');
  }

  private renderDispatchStatus(): void {
    const statusEl = this.container.querySelector('#qin1-dispatch-status');
    if (!statusEl) return;
    statusEl.textContent = this.dispatchMessage;
    statusEl.className = 'qin1-status-line';
    if (this.dispatchStatus === 'VERIFIED') statusEl.classList.add('ack-ok');
    else if (this.dispatchStatus === 'ERROR') statusEl.classList.add('ack-err');
    else if (this.dispatchStatus === 'ELEVATING' || this.dispatchStatus === 'AWAITING_ACK') {
      statusEl.classList.add('tag-solar');
    }
  }

  private renderVerificationSummary(): void {
    const grid = this.container.querySelector('#qin1-verification-grid');
    const matchBadge = this.container.querySelector('#qin1-match-badge');
    if (!grid || !matchBadge) return;

    const localBits = this.latestEval.valid ? this.latestEval.outputBits.join('') : '--';
    const localVal = this.latestEval.valid ? this.latestEval.outputUnsignedValue.toString() : '--';
    const localMsb =
      this.latestEval.valid && this.latestEval.outputBits.length > 0
        ? `0b${[...this.latestEval.outputBits].reverse().join('')}`
        : '--';

    const srv = this.lastAck?.circuitEval ?? null;
    if (!srv) {
      matchBadge.textContent = this.dispatchStatus === 'AWAITING_ACK' ? 'AWAITING ACK' : 'LOCAL ONLY';
      matchBadge.className = 'badge';
    } else {
      const sameBits = srv.output_bits.join('') === localBits;
      const sameSoldiers = srv.total_soldiers === this.latestEval.totalSoldiers;
      const sameFormation =
        this.lastDispatchedFormationId === null || srv.formation_id === this.lastDispatchedFormationId;
      if (sameFormation && sameBits && sameSoldiers && this.latestEval.valid) {
        matchBadge.textContent = 'LOCAL == SERVER [EXACT]';
        matchBadge.className = 'badge badge-stable';
      } else if (!sameFormation) {
        matchBadge.textContent = 'PRIOR RUN SHOWN';
        matchBadge.className = 'badge badge-brass';
      } else {
        matchBadge.textContent = 'DIFF FROM LOCAL';
        matchBadge.className = 'badge badge-chaotic';
      }
    }

    grid.innerHTML = `
      <div class="qin1-verify-pane">
        <div class="qin1-verify-title">LOCAL SIMULATOR PREVIEW</div>
        <div class="qin1-kv"><span>Gates</span><span>${this.latestEval.gateCount}</span></div>
        <div class="qin1-kv"><span>Total Soldiers</span><span>${this.latestEval.totalSoldiers}</span></div>
        <div class="qin1-kv"><span>Output Bits (LSB)</span><span>[${localBits}]</span></div>
        <div class="qin1-kv"><span>Binary (MSB)</span><span>${localMsb}</span></div>
        <div class="qin1-kv"><span>Unsigned Value</span><span class="tag-solar">${localVal}</span></div>
        <div class="qin1-kv"><span>Topology</span><span>${this.latestEval.isSequentialFeedback ? 'SEQUENTIAL' : 'DAG'}</span></div>
      </div>

      <div class="qin1-verify-pane ${srv ? 'qin1-verify-pane-active' : ''}">
        <div class="qin1-verify-title">SERVER COMMAND_ACK (AUTHORITATIVE)</div>
        ${
          srv
            ? `
              <div class="qin1-kv"><span>Formation ID</span><span>${escapeHtml(srv.formation_id)}</span></div>
              <div class="qin1-kv"><span>Gates / Soldiers</span><span>${srv.gate_count} / ${srv.total_soldiers}</span></div>
              <div class="qin1-kv"><span>Output Bits (LSB)</span><span>[${srv.output_bits.join('')}]</span></div>
              <div class="qin1-kv"><span>Unsigned Value</span><span class="ack-ok">${srv.output_unsigned_value}</span></div>
              <div class="qin1-kv"><span>Faults Corrected</span><span class="${srv.soldier_faults_corrected > 0 ? 'tag-omen' : 'tag-muted'}">${srv.soldier_faults_corrected}</span></div>
              <div class="qin1-kv"><span>ACK Seq / Code</span><span>#${this.lastAck?.clientSeq ?? '--'} / ${escapeHtml(this.lastAck?.code ?? '')}</span></div>
            `
            : `<div class="qin1-verify-empty">Press [ DISPATCH TO QIN-1 SERVER ENGINE ] to execute on the authoritative Rust epoch-engine.</div>`
        }
      </div>
    `;
  }

  /* ======================================================================
   * High-DPI Canvas Formation Schematic & Light Cavalry System Bus Renderer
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

    // 1. Background obsidian slate + drafting millimeter grid
    ctx.fillStyle = PALETTE.bgSlate;
    ctx.fillRect(0, 0, w, h);

    ctx.strokeStyle = PALETTE.gridMinor;
    ctx.lineWidth = 1;
    ctx.beginPath();
    for (let x = 24; x < w; x += 24) {
      ctx.moveTo(x + 0.5, 0);
      ctx.lineTo(x + 0.5, h);
    }
    for (let y = 24; y < h; y += 24) {
      ctx.moveTo(0, y + 0.5);
      ctx.lineTo(w, y + 0.5);
    }
    ctx.stroke();

    ctx.strokeStyle = PALETTE.gridMajor;
    ctx.beginPath();
    for (let x = 96; x < w; x += 96) {
      ctx.moveTo(x + 0.5, 0);
      ctx.lineTo(x + 0.5, h);
    }
    for (let y = 96; y < h; y += 96) {
      ctx.moveTo(0, y + 0.5);
      ctx.lineTo(w, y + 0.5);
    }
    ctx.stroke();

    // Subtle brass corner brackets
    this.drawCornerBrackets(ctx, 8, 8, w - 16, h - 16, 10);

    // Zone layout measurements
    const padX = Math.max(18, Math.min(28, w * 0.025));
    const headerY = 26;
    const busFooterY = h - 22;
    const workTop = 44;
    const workBottom = busFooterY - 12;
    const workH = Math.max(160, workBottom - workTop);

    const leftColW = Math.min(138, Math.max(96, w * 0.14));
    const rightColW = Math.min(168, Math.max(118, w * 0.17));
    const leftX = padX;
    const rightX = w - padX - rightColW;
    const midLeft = leftX + leftColW + 28;
    const midRight = rightX - 28;
    const midW = Math.max(180, midRight - midLeft);

    // Vertical divider guides
    ctx.strokeStyle = 'rgba(140, 106, 61, 0.25)';
    ctx.setLineDash([3, 4]);
    ctx.beginPath();
    ctx.moveTo(leftX + leftColW + 12, headerY - 8);
    ctx.lineTo(leftX + leftColW + 12, busFooterY - 6);
    ctx.moveTo(rightX - 12, headerY - 8);
    ctx.lineTo(rightX - 12, busFooterY - 6);
    ctx.stroke();
    ctx.setLineDash([]);

    // Zone headers
    ctx.font = '600 9.5px "JetBrains Mono", "SF Mono", ui-monospace, monospace';
    ctx.fillStyle = PALETTE.brassDim;
    ctx.textAlign = 'left';
    ctx.textBaseline = 'middle';
    ctx.fillText('CMD BANNERS', leftX, headerY);
    ctx.fillText('HUMAN FORMATION MATRIX (GATES & SOLDIERS)', midLeft, headerY);
    ctx.textAlign = 'right';
    ctx.fillText('OUTPUT REGISTER', w - padX, headerY);

    // 2. Primary input command banners (Left column)
    const pinLabels = this.getCurrentPinLabels();
    const inputPorts: Point[] = [];
    const inputStep = workH / PRIMARY_INPUT_COUNT;
    for (let i = 0; i < PRIMARY_INPUT_COUNT; i += 1) {
      const cy = workTop + inputStep * (i + 0.5);
      const val = this.primaryInputs[i];
      const bx = leftX;
      const bw = leftColW;
      const bh = Math.min(46, Math.max(36, inputStep - 12));
      const by = cy - bh / 2;

      ctx.fillStyle = PALETTE.bgPanel;
      ctx.fillRect(bx, by, bw, bh);
      ctx.strokeStyle = val === 1 ? PALETTE.brass : PALETTE.borderStrong;
      ctx.lineWidth = val === 1 ? 1.25 : 1;
      ctx.strokeRect(bx + 0.5, by + 0.5, bw - 1, bh - 1);

      // Draw crisp monochrome flag icon on pole
      this.drawFlagIcon(ctx, bx + 12, cy, 16, val);

      ctx.textAlign = 'left';
      ctx.fillStyle = PALETTE.textPrimary;
      ctx.font = '600 10px "JetBrains Mono", ui-monospace, monospace';
      ctx.fillText(`IN[${i}]`, bx + 36, cy - 6);
      ctx.fillStyle = PALETTE.textMuted;
      ctx.font = '400 9px "JetBrains Mono", ui-monospace, monospace';
      ctx.fillText(pinLabels[i], bx + 36, cy + 7);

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
    const gateBoxW = Math.min(138, Math.max(94, colSlotW - 28));
    const gateLayoutById = new Map<number, GateBoxLayout>();

    for (let l = 0; l < layersCount; l += 1) {
      const colGates = gatesByLayer[l];
      if (colGates.length === 0) continue;
      const cx = midLeft + colSlotW * (l + 0.5);
      const rowStep = workH / colGates.length;
      const boxH = Math.min(62, Math.max(46, rowStep - 12));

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
    const registerBlockH = Math.max(100, workH - 68);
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

    // 5. Build orthogonal Light Cavalry System Bus traces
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
            const midX = (srcLayout.outPort.x + dst.x) * 0.5 + ((i - 0.5) * 6);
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

    // Output register traces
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

    // Draw traces first (behind boxes)
    for (const tr of traces) {
      this.drawWireTrace(ctx, tr);
    }

    // Draw animated Light Cavalry courier pulses along traces
    for (const tr of traces) {
      this.drawCavalryPulse(ctx, tr, timeSec);
    }

    // 6. Draw Gate Formation Units with exact 2 or 3 soldier cells
    for (const layout of gateLayoutById.values()) {
      const g = layout.gate;
      // Draw crisp stub badge for grounded/constant inputs (e.g. Cin=0 on 2-bit adder)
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
        ctx.font = '700 7px "JetBrains Mono", ui-monospace, monospace';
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
      ctx.fillStyle = PALETTE.bgPanel;
      ctx.fillRect(bx, slot.y, bw, slot.h);
      ctx.strokeStyle = val === 1 ? PALETTE.brass : PALETTE.borderStrong;
      ctx.lineWidth = val === 1 ? 1.4 : 1;
      ctx.strokeRect(bx + 0.5, slot.y + 0.5, bw - 1, slot.h - 1);

      const cy = slot.y + slot.h / 2;
      this.drawFlagIcon(ctx, bx + 12, cy, 14, val);

      ctx.textAlign = 'left';
      ctx.fillStyle = PALETTE.textPrimary;
      ctx.font = '600 10px "JetBrains Mono", ui-monospace, monospace';
      ctx.fillText(`OUT[${slot.bitIdx}]`, bx + 34, cy - 5);
      ctx.fillStyle = PALETTE.textMuted;
      ctx.font = '400 8.5px "JetBrains Mono", ui-monospace, monospace';
      const valLabel = val === null ? 'Hi-Z' : val === 1 ? 'BLK=1' : 'WHT=0';
      ctx.fillText(`<- G${slot.gateId} // ${valLabel}`, bx + 34, cy + 7);
    }

    // Unsigned readout summary plate at bottom-right
    const sumY = workTop + registerBlockH + 8;
    const sumH = Math.max(50, workBottom - sumY);
    ctx.fillStyle = '#0B1018';
    ctx.fillRect(rightX, sumY, rightColW, sumH);
    ctx.strokeStyle = PALETTE.brassDim;
    ctx.lineWidth = 1;
    ctx.strokeRect(rightX + 0.5, sumY + 0.5, rightColW - 1, sumH - 1);

    ctx.textAlign = 'left';
    ctx.fillStyle = PALETTE.brassDim;
    ctx.font = '600 8.5px "JetBrains Mono", ui-monospace, monospace';
    ctx.fillText('UNSIGNED VALUE', rightX + 8, sumY + 12);

    ctx.fillStyle = PALETTE.brass;
    ctx.font = '700 17px "JetBrains Mono", ui-monospace, monospace';
    const valStr = this.latestEval.valid ? this.latestEval.outputUnsignedValue.toString() : '--';
    ctx.fillText(valStr, rightX + 8, sumY + 30);

    ctx.fillStyle = PALETTE.textMuted;
    ctx.font = '400 8.5px "JetBrains Mono", ui-monospace, monospace';
    const bitsStr = this.latestEval.valid ? `LSB [${this.latestEval.outputBits.join('')}]` : 'INVALID';
    ctx.fillText(`${bitsStr} // ${this.latestEval.totalSoldiers}S`, rightX + 8, sumY + sumH - 10);

    // 8. Light Cavalry System Bus footer channel
    ctx.strokeStyle = PALETTE.brassDim;
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(padX, busFooterY - 6);
    ctx.lineTo(w - padX, busFooterY - 6);
    ctx.stroke();

    // Marching tick marks simulating cavalry courier cadence
    const stride = 28;
    const offset = (timeSec * 22) % stride;
    ctx.fillStyle = PALETTE.brassDim;
    for (let x = padX + offset; x < w - padX - 8; x += stride) {
      ctx.fillRect(x, busFooterY - 7, 6, 2);
    }

    ctx.fillStyle = PALETTE.textDim;
    ctx.font = '500 9px "JetBrains Mono", ui-monospace, monospace';
    ctx.textAlign = 'left';
    ctx.fillText('LIGHT CAVALRY SYSTEM BUS // 轻骑兵系统总线', padX, busFooterY + 6);
    ctx.textAlign = 'right';
    ctx.fillText(
      `QIN-1 FORMATION // ${this.latestEval.gateCount} GATES / ${this.latestEval.totalSoldiers} SOLDIERS`,
      w - padX,
      busFooterY + 6,
    );

    ctx.restore();
  }

  private drawGateBox(ctx: CanvasRenderingContext2D, layout: GateBoxLayout): void {
    const { gate, x, y, w, h, outputBitIndex } = layout;
    const isOut = outputBitIndex >= 0;
    const outVal = this.latestEval.gateValues.get(gate.gate_id) ?? 0;

    // Box fill
    ctx.fillStyle = PALETTE.bgPanel;
    ctx.fillRect(x, y, w, h);

    // Header band
    const headH = 16;
    ctx.fillStyle = isOut ? 'rgba(140, 106, 61, 0.24)' : PALETTE.bgHeader;
    ctx.fillRect(x, y, w, headH);

    // Outer frame (double brass bezel for output gates)
    ctx.strokeStyle = isOut ? PALETTE.brass : PALETTE.borderStrong;
    ctx.lineWidth = isOut ? 1.4 : 1;
    ctx.strokeRect(x + 0.5, y + 0.5, w - 1, h - 1);

    if (isOut) {
      ctx.strokeStyle = 'rgba(196, 154, 91, 0.35)';
      ctx.lineWidth = 1;
      ctx.strokeRect(x - 2.5, y - 2.5, w + 5, h + 5);
    }

    // Header text
    ctx.textBaseline = 'middle';
    ctx.textAlign = 'left';
    ctx.font = '600 9px "JetBrains Mono", ui-monospace, monospace';
    ctx.fillStyle = isOut ? '#EDD7B0' : PALETTE.textPrimary;
    ctx.fillText(`G${gate.gate_id} ${gate.kind}`, x + 5, y + headH / 2 + 0.5);

    ctx.textAlign = 'right';
    ctx.fillStyle = PALETTE.textMuted;
    ctx.font = '400 8px "JetBrains Mono", ui-monospace, monospace';
    const tag = isOut ? `OUT${outputBitIndex} ${gateSoldierCount(gate.kind)}S` : `${gateSoldierCount(gate.kind)}S`;
    ctx.fillText(tag, x + w - 5, y + headH / 2 + 0.5);

    // Inside: exact 2 or 3 soldier cells
    const bodyTop = y + headH + 2;
    const bodyH = h - headH - 4;
    const soldierInVals: TriStateVal[] = gate.inputs.map((sig) => this.resolveDisplaySignal(sig));

    if (gate.kind === 'NOT') {
      // 2 soldiers: [Input observer] -> [Inverted output flagger]
      this.drawSoldierCell(ctx, x + 8, bodyTop + bodyH * 0.5, soldierInVals[0], 'IN');
      this.drawTinyArrow(ctx, x + 28, bodyTop + bodyH * 0.5, x + w - 30, bodyTop + bodyH * 0.5, outVal);
      this.drawSoldierCell(ctx, x + w - 20, bodyTop + bodyH * 0.5, outVal, 'O');
    } else {
      // 3 soldiers: 2 input observers on left + 1 output flagger on right
      this.drawSoldierCell(ctx, x + 8, bodyTop + bodyH * 0.28, soldierInVals[0], 'A');
      this.drawSoldierCell(ctx, x + 8, bodyTop + bodyH * 0.74, soldierInVals[1] ?? 0, gate.kind === 'TRI_STATE' ? 'E' : 'B');

      // Internal convergence lines
      ctx.strokeStyle = 'rgba(126, 139, 159, 0.35)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(x + 26, bodyTop + bodyH * 0.28);
      ctx.lineTo(x + w * 0.52, bodyTop + bodyH * 0.51);
      ctx.moveTo(x + 26, bodyTop + bodyH * 0.74);
      ctx.lineTo(x + w * 0.52, bodyTop + bodyH * 0.51);
      ctx.lineTo(x + w - 24, bodyTop + bodyH * 0.51);
      ctx.stroke();

      this.drawSoldierCell(ctx, x + w - 20, bodyTop + bodyH * 0.51, outVal, 'O');
    }
  }

  private drawSoldierCell(
    ctx: CanvasRenderingContext2D,
    leftX: number,
    cy: number,
    val: TriStateVal,
    label: string,
  ): void {
    const size = 12;
    const fy = cy - size / 2;

    // Small soldier head dot left of flag
    ctx.fillStyle = PALETTE.brassDim;
    ctx.beginPath();
    ctx.arc(leftX + 2, cy, 2, 0, Math.PI * 2);
    ctx.fill();

    // Flag square
    const fx = leftX + 6;
    if (val === null) {
      ctx.fillStyle = 'rgba(83, 96, 116, 0.22)';
      ctx.fillRect(fx, fy, size, size);
      ctx.strokeStyle = PALETTE.textMuted;
      ctx.setLineDash([2, 2]);
      ctx.lineWidth = 1;
      ctx.strokeRect(fx + 0.5, fy + 0.5, size - 1, size - 1);
      ctx.setLineDash([]);
      ctx.fillStyle = PALETTE.textMuted;
      ctx.font = '700 8px "JetBrains Mono", ui-monospace, monospace';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('Z', fx + size / 2, cy + 0.5);
    } else if (val === 1) {
      ctx.fillStyle = PALETTE.blackFlag;
      ctx.fillRect(fx, fy, size, size);
      ctx.strokeStyle = PALETTE.blackFlagBorder;
      ctx.lineWidth = 1.25;
      ctx.strokeRect(fx + 0.5, fy + 0.5, size - 1, size - 1);
      ctx.fillStyle = PALETTE.blackFlagText;
      ctx.font = '700 8px "JetBrains Mono", ui-monospace, monospace';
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
      ctx.font = '700 8px "JetBrains Mono", ui-monospace, monospace';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('0', fx + size / 2, cy + 0.5);
    }

    // Tiny role pin letter right/below for inputs
    if (label === 'E') {
      ctx.fillStyle = PALETTE.brassDim;
      ctx.font = '500 7px "JetBrains Mono", ui-monospace, monospace';
      ctx.textAlign = 'left';
      ctx.fillText('EN', fx + size + 3, cy + 0.5);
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
    // Flag pole
    ctx.strokeStyle = PALETTE.brassDim;
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.moveTo(x, top - 3);
    ctx.lineTo(x, top + size + 4);
    ctx.stroke();

    const fx = x + 2;
    if (val === null) {
      ctx.fillStyle = 'rgba(83, 96, 116, 0.25)';
      ctx.fillRect(fx, top, size, size);
      ctx.strokeStyle = PALETTE.textMuted;
      ctx.setLineDash([2, 2]);
      ctx.strokeRect(fx + 0.5, top + 0.5, size - 1, size - 1);
      ctx.setLineDash([]);
      ctx.fillStyle = PALETTE.textPrimary;
      ctx.font = '700 9px "JetBrains Mono", ui-monospace, monospace';
      ctx.textAlign = 'center';
      ctx.textBaseline = 'middle';
      ctx.fillText('Z', fx + size / 2, cy + 0.5);
    } else if (val === 1) {
      ctx.fillStyle = PALETTE.blackFlag;
      ctx.fillRect(fx, top, size, size);
      ctx.strokeStyle = PALETTE.blackFlagBorder;
      ctx.lineWidth = 1.4;
      ctx.strokeRect(fx + 0.5, top + 0.5, size - 1, size - 1);
      ctx.fillStyle = PALETTE.blackFlagText;
      ctx.font = '700 9px "JetBrains Mono", ui-monospace, monospace';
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
      ctx.font = '700 9px "JetBrains Mono", ui-monospace, monospace';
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
      ctx.strokeStyle = PALETTE.alert;
      ctx.setLineDash([4, 3]);
      ctx.lineWidth = 1.25;
    } else if (tr.signal === null) {
      ctx.strokeStyle = PALETTE.wireHiZ;
      ctx.setLineDash([2, 3]);
      ctx.lineWidth = 1;
    } else if (tr.signal === 1) {
      ctx.strokeStyle = 'rgba(196, 154, 91, 0.78)';
      ctx.setLineDash([]);
      ctx.lineWidth = 1.6;
    } else {
      ctx.strokeStyle = 'rgba(143, 163, 188, 0.42)';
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

    // Subtle trail dot
    const ptTrail = samplePolyline(tr.points, (t + 0.96) % 1);
    ctx.fillStyle =
      tr.isFeedback
        ? 'rgba(184, 74, 57, 0.45)'
        : tr.signal === 1
          ? 'rgba(196, 154, 91, 0.42)'
          : 'rgba(216, 224, 236, 0.22)';
    ctx.beginPath();
    ctx.arc(ptTrail.x, ptTrail.y, 1.8, 0, Math.PI * 2);
    ctx.fill();

    // Diamond Light Cavalry courier pulse marker
    const r = tr.signal === 1 ? 3.2 : 2.3;
    ctx.fillStyle = tr.isFeedback
      ? PALETTE.alert
      : tr.signal === 1
        ? '#F2CE91'
        : PALETTE.whiteFlag;
    ctx.beginPath();
    ctx.moveTo(pt.x, pt.y - r);
    ctx.lineTo(pt.x + r, pt.y);
    ctx.lineTo(pt.x, pt.y + r);
    ctx.lineTo(pt.x - r, pt.y);
    ctx.closePath();
    ctx.fill();
  }

  private drawCornerBrackets(
    ctx: CanvasRenderingContext2D,
    x: number,
    y: number,
    w: number,
    h: number,
    len: number,
  ): void {
    ctx.strokeStyle = PALETTE.brassDim;
    ctx.lineWidth = 1;
    ctx.beginPath();
    // Top-left
    ctx.moveTo(x, y + len);
    ctx.lineTo(x, y);
    ctx.lineTo(x + len, y);
    // Top-right
    ctx.moveTo(x + w - len, y);
    ctx.lineTo(x + w, y);
    ctx.lineTo(x + w, y + len);
    // Bottom-right
    ctx.moveTo(x + w, y + h - len);
    ctx.lineTo(x + w, y + h);
    ctx.lineTo(x + w - len, y + h);
    // Bottom-left
    ctx.moveTo(x + len, y + h);
    ctx.lineTo(x, y + h);
    ctx.lineTo(x, y + h - len);
    ctx.stroke();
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
