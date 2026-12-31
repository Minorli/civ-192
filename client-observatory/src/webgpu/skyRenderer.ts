import type {
  AtmosphericSnowPhase,
  CatastropheKind,
  SkyObservationSnapshot,
} from '../net/protocol.ts';
import { Astrolabe2DRenderer } from './astrolabe2d.ts';
import celestialDomeWgsl from './celestialDome.wgsl?raw';

export type RenderBackendMode = 'WEBGPU' | 'ASTROLABE_2D';

export interface RendererStatus {
  mode: RenderBackendMode;
  reason: string;
}

const UNIFORM_FLOAT_COUNT = 56; // 224 bytes, 16-byte aligned (includes exodus_state vec4).

function snowPhaseIndex(phase: AtmosphericSnowPhase): number {
  switch (phase) {
    case 'WATER_SNOW':
      return 1;
    case 'DRY_ICE_SNOW':
      return 2;
    case 'SOLID_OXYGEN_NITROGEN_SNOW':
      return 3;
    default:
      return 0;
  }
}

function catastropheIndex(kind: CatastropheKind): number {
  switch (kind) {
    case 'ETERNAL_NIGHT':
      return 1;
    case 'GIANT_SUN_INFERNO':
      return 2;
    case 'DUAL_SUN_ZENITH':
      return 3;
    case 'TRI_SOLAR_ZENITH':
      return 4;
    case 'TRI_SOLAR_SYZYGY':
      return 5;
    case 'GREAT_RIP':
      return 6;
    default:
      return 0;
  }
}

function skyDirFromAngles(azRad: number, elRad: number): [number, number, number] {
  const cosEl = Math.cos(elRad);
  return [Math.sin(azRad) * cosEl, Math.sin(elRad), Math.cos(azRad) * cosEl];
}

/**
 * Dual-mode celestial dome renderer:
 * 1. Genuine WebGPU WGSL hemisphere shader when `navigator.gpu` is available (HTTPS / localhost).
 * 2. Automatic high-DPI Canvas2D Polar Stereographic Astrolabe fallback over plain HTTP LAN.
 */
export class CelestialSkyRenderer {
  private readonly canvas: HTMLCanvasElement;
  private status: RendererStatus = {
    mode: 'ASTROLABE_2D',
    reason: 'Initializing...',
  };

  private device: GPUDevice | null = null;
  private context: GPUCanvasContext | null = null;
  private pipeline: GPURenderPipeline | null = null;
  private uniformBuffer: GPUBuffer | null = null;
  private bindGroup: GPUBindGroup | null = null;
  private readonly uniformData = new Float32Array(UNIFORM_FLOAT_COUNT);

  private fallback: Astrolabe2DRenderer | null = null;

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
  }

  public async init(): Promise<RendererStatus> {
    if (window.isSecureContext && 'gpu' in navigator && navigator.gpu) {
      try {
        const adapter = await navigator.gpu.requestAdapter({
          powerPreference: 'high-performance',
        });
        if (!adapter) {
          throw new Error('No WebGPU adapter exposed');
        }
        const device = await adapter.requestDevice();
        const context = this.canvas.getContext('webgpu');
        if (!context) {
          throw new Error('WebGPU canvas context unavailable');
        }

        const format = navigator.gpu.getPreferredCanvasFormat();
        context.configure({
          device,
          format,
          alphaMode: 'opaque',
        });

        const shaderModule = device.createShaderModule({
          label: 'civ192-celestial-dome-wgsl',
          code: celestialDomeWgsl,
        });

        const uniformBuffer = device.createBuffer({
          label: 'civ192-sky-uniforms',
          size: this.uniformData.byteLength,
          usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
        });

        const pipeline = device.createRenderPipeline({
          label: 'civ192-celestial-dome-pipeline',
          layout: 'auto',
          vertex: {
            module: shaderModule,
            entryPoint: 'vs_main',
          },
          fragment: {
            module: shaderModule,
            entryPoint: 'fs_main',
            targets: [{ format }],
          },
          primitive: {
            topology: 'triangle-list',
          },
        });

        const bindGroup = device.createBindGroup({
          label: 'civ192-sky-bind-group',
          layout: pipeline.getBindGroupLayout(0),
          entries: [
            {
              binding: 0,
              resource: { buffer: uniformBuffer },
            },
          ],
        });

        device.lost.then(() => {
          this.device = null;
          this.pipeline = null;
          this.bindGroup = null;
          this.fallback = new Astrolabe2DRenderer(this.canvas);
          this.status = {
            mode: 'ASTROLABE_2D',
            reason: 'WebGPU device lost; switched to Astrolabe 2D fallback',
          };
        });

        this.device = device;
        this.context = context;
        this.pipeline = pipeline;
        this.uniformBuffer = uniformBuffer;
        this.bindGroup = bindGroup;
        this.status = {
          mode: 'WEBGPU',
          reason: 'WGSL celestial dome active (Secure Context)',
        };
        return this.status;
      } catch (err) {
        const msg = err instanceof Error ? err.message : 'WebGPU init failed';
        this.fallback = new Astrolabe2DRenderer(this.canvas);
        this.status = {
          mode: 'ASTROLABE_2D',
          reason: `Secure Context Astrolabe fallback (${msg})`,
        };
        return this.status;
      }
    }

    const reason = window.isSecureContext
      ? 'Browser lacks navigator.gpu; Astrolabe 2D active'
      : 'Plain HTTP context restricts navigator.gpu; use Lucky HTTPS proxy for WebGPU';
    this.fallback = new Astrolabe2DRenderer(this.canvas);
    this.status = {
      mode: 'ASTROLABE_2D',
      reason,
    };
    return this.status;
  }

  public getStatus(): RendererStatus {
    return this.status;
  }

  public render(snapshot: SkyObservationSnapshot, timeSec: number): void {
    if (
      this.device &&
      this.context &&
      this.pipeline &&
      this.uniformBuffer &&
      this.bindGroup
    ) {
      this.renderWebGpu(snapshot, timeSec);
      return;
    }
    this.fallback?.render(snapshot, timeSec);
  }

  private renderWebGpu(snapshot: SkyObservationSnapshot, timeSec: number): void {
    const device = this.device!;
    const context = this.context!;
    const pipeline = this.pipeline!;
    const uniformBuffer = this.uniformBuffer!;
    const bindGroup = this.bindGroup!;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const width = Math.max(1, Math.round(this.canvas.clientWidth * dpr));
    const height = Math.max(1, Math.round(this.canvas.clientHeight * dpr));

    if (this.canvas.width !== width || this.canvas.height !== height) {
      this.canvas.width = width;
      this.canvas.height = height;
    }

    const d = this.uniformData;
    // resolution_time_temp (offset 0)
    d[0] = width;
    d[1] = height;
    d[2] = timeSec;
    d[3] = snapshot.surface_temp_kelvin;

    // env_state (offset 4)
    d[4] = snapshot.surface_radiative_flux_wm2;
    d[5] = snowPhaseIndex(snapshot.snow_phase);
    d[6] = snapshot.era === 'CHAOTIC_ERA' ? 1 : 0;
    d[7] = catastropheIndex(snapshot.active_catastrophe);

    // moon_exit (offset 8)
    d[8] = snapshot.giant_moon_present ? 1 : 0;
    d[9] = snapshot.giant_moon_azimuth_rad;
    d[10] = snapshot.giant_moon_elevation_rad;
    d[11] = snapshot.exit_portal_active ? 1 : 0;

    // moon_dir (offset 12)
    const mDir = skyDirFromAngles(snapshot.giant_moon_azimuth_rad, snapshot.giant_moon_elevation_rad);
    d[12] = mDir[0];
    d[13] = mDir[1];
    d[14] = mDir[2];
    d[15] = Math.log10(Math.max(1, snapshot.time_compression_factor));

    // exodus_state (offset 16)
    d[16] = Math.max(0, Math.min(1000, snapshot.exodus_ships_completed));
    d[17] = snapshot.exodus_fleet_ignited ? 1 : 0;
    d[18] = 0;
    d[19] = 0;

    // stars[3] (offset 20, stride 12 floats = 48 bytes)
    for (let i = 0; i < 3; i++) {
      const s = snapshot.stars[i];
      const base = 20 + i * 12;
      d[base + 0] = s.azimuth_rad;
      d[base + 1] = s.elevation_rad;
      d[base + 2] = s.angular_diameter_rad;
      d[base + 3] = s.apparent_magnitude;

      d[base + 4] = s.polarization_state === 'FLYING_STAR' ? 1 : 0;
      d[base + 5] = s.transverse_angular_vel;
      d[base + 6] = s.eclipsed ? 1 : 0;
      d[base + 7] = s.stationary_omen ? 1 : 0;

      const sDir = skyDirFromAngles(s.azimuth_rad, s.elevation_rad);
      d[base + 8] = sDir[0];
      d[base + 9] = sDir[1];
      d[base + 10] = sDir[2];
      d[base + 11] = s.star_index;
    }

    device.queue.writeBuffer(uniformBuffer, 0, d.buffer, d.byteOffset, d.byteLength);

    const textureView = context.getCurrentTexture().createView();
    const encoder = device.createCommandEncoder();
    const pass = encoder.beginRenderPass({
      colorAttachments: [
        {
          view: textureView,
          clearValue: { r: 0.032, g: 0.042, b: 0.065, a: 1.0 },
          loadOp: 'clear',
          storeOp: 'store',
        },
      ],
    });
    pass.setPipeline(pipeline);
    pass.setBindGroup(0, bindGroup);
    pass.draw(3, 1, 0, 0);
    pass.end();
    device.queue.submit([encoder.finish()]);
  }
}
