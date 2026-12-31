// Civilization No. 192 (civ-192) — Celestial Dome WGSL Shader
// Drives real-time WebGPU hemisphere sky projection from SkyObservationSnapshot.
// Strictly follows the Fog-of-Astrophysics contract (surface angular projections only).

struct StarUniform {
  angles_mag: vec4<f32>, // x: az_rad, y: el_rad, z: ang_diam_rad, w: apparent_mag
  flags: vec4<f32>,      // x: polarization (0=SOLAR, 1=FLYING), y: omega_t, z: eclipsed, w: stationary_omen
  dir: vec4<f32>,        // xyz: sky unit dir (x=East, y=Up, z=North), w: reserved
};

struct SkyUniforms {
  resolution_time_temp: vec4<f32>, // x: width, y: height, z: time_sec, w: temp_kelvin
  env_state: vec4<f32>,            // x: flux_wm2, y: snow_phase(0..3), z: era(0/1), w: catastrophe_id(0..6)
  moon_exit: vec4<f32>,            // x: moon_present, y: moon_az, z: moon_el, w: exit_active
  moon_dir: vec4<f32>,             // xyz: moon unit dir, w: time_compression_log
  exodus_state: vec4<f32>,         // x: ships_completed (0..1000), y: fleet_ignited (0/1), zw: reserved
  stars: array<StarUniform, 3>,
};

@group(0) @binding(0) var<uniform> u: SkyUniforms;

struct VertexOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOut {
  // Full-screen oversized triangle
  var positions = array<vec2<f32>, 3>(
    vec2<f32>(-1.0, -1.0),
    vec2<f32>(3.0, -1.0),
    vec2<f32>(-1.0, 3.0),
  );
  let p = positions[vid];
  var out: VertexOut;
  out.pos = vec4<f32>(p, 0.0, 1.0);
  out.uv = p * 0.5 + vec2<f32>(0.5, 0.5);
  return out;
}

const PI: f32 = 3.14159265359;

fn hash21(p: vec2<f32>) -> f32 {
  var q = fract(p * vec2<f32>(234.34, 435.345));
  q += dot(q, q + 34.23);
  return fract(q.x * q.y);
}

fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let s = f * f * (3.0 - 2.0 * f);
  let a = hash21(i);
  let b = hash21(i + vec2<f32>(1.0, 0.0));
  let c = hash21(i + vec2<f32>(0.0, 1.0));
  let d = hash21(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

fn fbm(p_in: vec2<f32>) -> f32 {
  var p = p_in;
  var v = 0.0;
  var a = 0.5;
  for (var i: i32 = 0; i < 4; i++) {
    v += a * noise2(p);
    p = p * 2.03 + vec2<f32>(13.1, 7.7);
    a *= 0.5;
  }
  return v;
}

fn starfield(dir: vec3<f32>, intensity: f32) -> vec3<f32> {
  // Spherical projection hash grid for crisp silver-flame background stars
  let az = atan2(dir.x, dir.z);
  let el = asin(clamp(dir.y, -1.0, 1.0));
  let g = vec2<f32>(az * 42.0, el * 42.0);
  let cell = floor(g);
  let f = fract(g) - vec2<f32>(0.5, 0.5);
  let rnd = hash21(cell);
  if (rnd < 0.90) {
    return vec3<f32>(0.0);
  }
  let offset = vec2<f32>(hash21(cell + 17.3) - 0.5, hash21(cell + 43.1) - 0.5) * 0.65;
  let d = length(f - offset);
  let twinkle = 0.82 + 0.18 * sin(u.resolution_time_temp.z * (1.2 + rnd * 3.0) + rnd * 91.0);
  let core = smoothstep(0.065, 0.0, d) * twinkle;
  let tint = mix(vec3<f32>(0.76, 0.85, 1.0), vec3<f32>(0.98, 0.93, 0.85), fract(rnd * 31.7));
  return tint * core * intensity * (0.45 + 0.95 * fract(rnd * 13.3));
}

fn render_snow_layer(uv: vec2<f32>, time: f32, phase: f32) -> vec3<f32> {
  if (phase < 0.5) {
    return vec3<f32>(0.0);
  }
  var acc = vec3<f32>(0.0);
  // 3 parallax drift planes
  for (var layer: i32 = 0; layer < 3; layer++) {
    let lf = f32(layer);
    let scale = 14.0 + lf * 9.0;
    let speed = (0.08 + lf * 0.045) * (1.0 + 0.2 * phase);
    var p = uv * scale;
    p.x += sin(time * (0.4 + lf * 0.15) + p.y * 0.65) * 0.45 + time * (0.03 + lf * 0.02);
    p.y += time * speed * scale * 0.16;
    let cell = floor(p);
    let f = fract(p) - vec2<f32>(0.5, 0.5);
    let r = hash21(cell + lf * 29.7);
    let threshold = select(0.84, 0.78, phase > 1.5);
    if (r > threshold) {
      let jitter = vec2<f32>(hash21(cell + 7.1) - 0.5, hash21(cell + 19.3) - 0.5) * 0.55;
      let delta = f - jitter;
      if (phase < 1.5) {
        // Stage 1: Water vapor crystalline white snow
        let d = length(delta);
        let flake = smoothstep(0.11, 0.01, d);
        acc += vec3<f32>(0.84, 0.90, 0.98) * flake * (0.35 + lf * 0.14);
      } else if (phase < 2.5) {
        // Stage 2: Heavy dark CO2 dry-ice shards ("condensed darkness")
        let d = length(delta * vec2<f32>(0.85, 1.35));
        let flake = smoothstep(0.15, 0.02, d);
        let rim = smoothstep(0.16, 0.10, d) - smoothstep(0.10, 0.04, d);
        acc += vec3<f32>(0.18, 0.22, 0.30) * flake * 0.75 + vec3<f32>(0.48, 0.58, 0.72) * rim * 0.38;
      } else {
        // Stage 3: Solid O2 / N2 translucent pale-blue mica flakes
        let ang = time * 1.4 + r * 20.0;
        let ca = cos(ang);
        let sa = sin(ang);
        let rot = vec2<f32>(delta.x * ca - delta.y * sa, delta.x * sa + delta.y * ca);
        let d = max(abs(rot.x) * 1.15, abs(rot.y) * 2.1);
        let flake = smoothstep(0.14, 0.02, d);
        let shimmer = 0.65 + 0.35 * sin(time * 3.8 + r * 62.0);
        acc += vec3<f32>(0.42, 0.76, 0.98) * flake * shimmer * (0.48 + lf * 0.12);
      }
    }
  }
  return acc;
}

fn render_exodus_array(
  p: vec2<f32>,
  dome_radius: f32,
  time: f32,
  ships_completed: f32,
  ignited: f32,
) -> vec3<f32> {
  if (ships_completed < 0.5) {
    return vec3<f32>(0.0);
  }
  let center = vec2<f32>(0.0, 0.24 * dome_radius);
  let dp = p - center;
  let hw = 0.21 * dome_radius;
  let cell_sz = (hw * 2.0) / 30.0;
  let escort_off = hw + cell_sz * 1.45;
  let escort_half = hw * 0.86;
  let escort_step = (escort_half * 2.0) / 25.0;
  var acc = vec3<f32>(0.0);

  // Subtle brass square formation scaffold outline
  let box_d = max(abs(dp.x), abs(dp.y));
  let frame_line = smoothstep(0.0028, 0.0007, abs(box_d - (hw + cell_sz * 0.48)));
  let scaffold_tint = mix(vec3<f32>(0.55, 0.42, 0.24), vec3<f32>(1.0, 0.88, 0.62), ignited);
  acc += scaffold_tint * frame_line * select(0.28, 0.42, ignited > 0.5);

  // Broad golden-white radiance flooding the dawn sky dome when ignited
  if (ignited > 0.5) {
    let pulse = 0.94 + 0.06 * sin(time * 2.4);
    let box_dist = length(max(abs(dp) - vec2<f32>(hw, hw), vec2<f32>(0.0)));
    let bloom_inner = exp(-box_dist / (0.14 * dome_radius)) * 0.52;
    let bloom_sky = exp(-length(dp) / (0.85 * dome_radius)) * 0.44;
    acc += vec3<f32>(1.0, 0.90, 0.68) * (bloom_inner + bloom_sky) * pulse;
  }

  // Inner 30 x 30 square matrix (900 starships, O(1) cell lookup)
  if (abs(dp.x) <= hw + cell_sz * 0.5 && abs(dp.y) <= hw + cell_sz * 0.5) {
    let col = i32(clamp(floor((dp.x + hw) / cell_sz), 0.0, 29.0));
    let row = i32(clamp(floor((hw - dp.y) / cell_sz), 0.0, 29.0));
    let slot = f32(row * 30 + col);
    if (slot < ships_completed) {
      let cc = vec2<f32>(
        -hw + (f32(col) + 0.5) * cell_sz,
        hw - (f32(row) + 0.5) * cell_sz,
      );
      let d = length(dp - cc) / cell_sz;
      let is_frontier = slot >= ships_completed - 24.0 && ignited < 0.5;
      let twinkle = select(
        0.90 + 0.10 * sin(time * 4.5 + slot * 0.73),
        0.55 + 0.45 * sin(time * 6.0 + slot * 0.37),
        is_frontier,
      );
      if (ignited > 0.5) {
        let core = exp(-d * 3.8) * 1.45;
        let spark = exp(-d * 10.5) * 0.85;
        acc += (vec3<f32>(1.0, 0.96, 0.84) * core + vec3<f32>(1.0, 1.0, 0.96) * spark) * twinkle;
      } else {
        let beacon = smoothstep(0.36, 0.06, d) * twinkle;
        let tint = mix(vec3<f32>(0.77, 0.60, 0.36), vec3<f32>(0.98, 0.84, 0.52), select(0.0, 0.8, is_frontier));
        acc += tint * beacon * 0.88;
      }
    }
  }

  // Outer 100 perimeter escort starships (25 per edge, slots 900..999)
  let top_d = abs(dp.y - escort_off);
  let bot_d = abs(dp.y + escort_off);
  let right_d = abs(dp.x - escort_off);
  let left_d = abs(dp.x + escort_off);
  var e_slot = -1.0;
  var e_dist = 999.0;

  if (top_d < cell_sz * 0.9 && abs(dp.x) <= escort_half) {
    let idx = clamp(floor((dp.x + escort_half) / escort_step), 0.0, 24.0);
    let ec = vec2<f32>(-escort_half + (idx + 0.5) * escort_step, escort_off);
    e_slot = 900.0 + idx;
    e_dist = length(dp - ec) / cell_sz;
  } else if (right_d < cell_sz * 0.9 && abs(dp.y) <= escort_half) {
    let idx = clamp(floor((escort_half - dp.y) / escort_step), 0.0, 24.0);
    let ec = vec2<f32>(escort_off, escort_half - (idx + 0.5) * escort_step);
    e_slot = 925.0 + idx;
    e_dist = length(dp - ec) / cell_sz;
  } else if (bot_d < cell_sz * 0.9 && abs(dp.x) <= escort_half) {
    let idx = clamp(floor((escort_half - dp.x) / escort_step), 0.0, 24.0);
    let ec = vec2<f32>(escort_half - (idx + 0.5) * escort_step, -escort_off);
    e_slot = 950.0 + idx;
    e_dist = length(dp - ec) / cell_sz;
  } else if (left_d < cell_sz * 0.9 && abs(dp.y) <= escort_half) {
    let idx = clamp(floor((dp.y + escort_half) / escort_step), 0.0, 24.0);
    let ec = vec2<f32>(-escort_off, -escort_half + (idx + 0.5) * escort_step);
    e_slot = 975.0 + idx;
    e_dist = length(dp - ec) / cell_sz;
  }

  if (e_slot >= 0.0 && e_slot < ships_completed) {
    if (ignited > 0.5) {
      acc += vec3<f32>(1.0, 0.95, 0.82) * exp(-e_dist * 4.0) * 1.4;
    } else {
      acc += vec3<f32>(0.85, 0.68, 0.42) * smoothstep(0.36, 0.06, e_dist) * 0.85;
    }
  }

  return acc;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
  let res = u.resolution_time_temp.xy;
  let time = u.resolution_time_temp.z;
  let temp_k = u.resolution_time_temp.w;
  let flux = u.env_state.x;
  let snow_phase = u.env_state.y;
  let catastrophe = u.env_state.w;
  let moon_present = u.moon_exit.x;
  let exit_active = u.moon_exit.w;

  let aspect = res.x / max(res.y, 1.0);
  // Centered normalized coordinates where unit circle = horizon ring
  let p = vec2<f32>((in.uv.x - 0.5) * 2.0 * aspect, (in.uv.y - 0.5) * 2.0);
  let r = length(p);
  let dome_radius = 0.92;
  let rn = r / dome_radius;

  // Outside the astrolabe horizon bezel
  var color = vec3<f32>(0.032, 0.042, 0.065);

  if (rn <= 1.16) {
    // Map disk point to upper hemisphere ray direction (stereographic-equidistant hybrid)
    // x = East, y = Up (zenith), z = North (top of viewport)
    let clamped_r = min(rn, 1.0);
    let el = (1.0 - clamped_r) * (PI * 0.5);
    let cos_el = cos(el);
    let az = atan2(p.x, p.y);
    let ray = normalize(vec3<f32>(sin(az) * cos_el, sin(el), cos(az) * cos_el));

    // Temperature & radiative-flux driven atmospheric color palette
    let cold_t = clamp((220.0 - temp_k) / 165.0, 0.0, 1.0);
    let heat_t = clamp((temp_k - 320.0) / 360.0 + clamp((flux - 2400.0) / 18000.0, 0.0, 0.8), 0.0, 1.0);
    let is_eternal_night = select(0.0, 1.0, catastrophe > 0.5 && catastrophe < 1.5);
    let is_inferno = select(0.0, 1.0, catastrophe > 1.5 && catastrophe < 4.5);

    let zenith_base = vec3<f32>(0.024, 0.035, 0.062);
    let horizon_base = vec3<f32>(0.075, 0.115, 0.175);

    let zenith_cold = vec3<f32>(0.010, 0.014, 0.032);
    let horizon_cold = vec3<f32>(0.065, 0.130, 0.215);

    let zenith_hot = vec3<f32>(0.24, 0.075, 0.045);
    let horizon_hot = vec3<f32>(0.58, 0.22, 0.09);

    var zenith_col = mix(zenith_base, zenith_cold, max(cold_t, is_eternal_night * 0.85));
    var horizon_col = mix(horizon_base, horizon_cold, max(cold_t, is_eternal_night * 0.72));

    zenith_col = mix(zenith_col, zenith_hot, max(heat_t, is_inferno * 0.55));
    horizon_col = mix(horizon_col, horizon_hot, max(heat_t, is_inferno * 0.65));

    let limb = pow(clamped_r, 2.35);
    color = mix(zenith_col, horizon_col, limb);

    // Subtle atmospheric veil turbulence
    let cloud = fbm(ray.xz * 2.4 + vec2<f32>(time * 0.012, -time * 0.008));
    color += (horizon_col * 0.18 + vec3<f32>(0.03, 0.025, 0.018) * heat_t) * cloud * (1.0 - cold_t * 0.75) * (0.25 + 0.5 * limb);

    // Background starfield (amplifies into silver flames during Eternal Night / solid O2-N2 snow)
    let star_clarity = mix(0.65, 1.85, max(cold_t, is_eternal_night)) * (1.0 - heat_t * 0.72);
    color += starfield(ray, star_clarity);

    // Subtle astronomical altitude rings & cardinal axes inside dome
    let ring30 = abs(clamped_r - 0.6667);
    let ring60 = abs(clamped_r - 0.3333);
    let grid_line = smoothstep(0.0045, 0.0008, min(ring30, ring60));
    let axis_line = smoothstep(0.0032, 0.0006, min(abs(p.x), abs(p.y))) * smoothstep(0.03, 0.09, rn);
    color += vec3<f32>(0.16, 0.22, 0.32) * (grid_line * 0.34 + axis_line * 0.22);

    // Subtle concentric declination arcs echoed from editorial hero SVG
    let off_arc = abs(length(p - vec2<f32>(0.28, 0.18)) - 0.52);
    color += vec3<f32>(0.55, 0.42, 0.24) * smoothstep(0.0032, 0.0006, off_arc) * 0.08;

    // Giant Moon (1/4-sky fractured post-Civ-191 Great Rip crescent)
    if (moon_present > 0.5) {
      let mdir = normalize(u.moon_dir.xyz);
      let m_el = asin(clamp(mdir.y, -1.0, 1.0));
      let m_rn = clamp(1.0 - m_el / (PI * 0.5), 0.0, 1.15);
      let m_az = atan2(mdir.x, mdir.z);
      let m_pos = vec2<f32>(sin(m_az) * m_rn, cos(m_az) * m_rn) * dome_radius;
      let dm = p - m_pos;
      let m_rad = 0.28;
      let md = length(dm);
      if (md < m_rad * 1.04) {
        let mask = smoothstep(m_rad, m_rad - 0.008, md);
        let z = sqrt(max(0.0, m_rad * m_rad - md * md));
        let nrm = normalize(vec3<f32>(dm.x, dm.y, z));
        // Illuminated from active solar direction
        let sun_l = normalize(vec3<f32>(0.72, 0.42, 0.55));
        let ndl = smoothstep(-0.18, 0.42, dot(nrm, sun_l));
        let mare = fbm(dm * 16.0 + vec2<f32>(3.1, 8.7));
        let crack = smoothstep(0.014, 0.0, abs(sin(dm.x * 22.0 + mare * 2.1) * 0.05 + dm.y * 0.55));
        let moon_col = mix(vec3<f32>(0.22, 0.29, 0.40), vec3<f32>(0.76, 0.84, 0.94), mare * 0.65 + 0.25);
        let lit = moon_col * (0.14 + 0.86 * ndl) + vec3<f32>(0.62, 0.78, 0.92) * crack * 0.28;
        let rim_gl = smoothstep(m_rad - 0.012, m_rad, md) * ndl;
        color = mix(color, lit * 0.42 + vec3<f32>(0.85, 0.90, 0.96) * rim_gl * 0.35, mask * 0.62);
      }
    }

    // Project all 3 stars (SOLAR_CORONA vs FLYING_STAR)
    for (var i: i32 = 0; i < 3; i++) {
      let s = u.stars[i];
      let s_az = s.angles_mag.x;
      let s_el = s.angles_mag.y;
      let s_ang = s.angles_mag.z;
      let is_flying = s.flags.x > 0.5;
      let is_eclipsed = s.flags.z > 0.5;
      let is_omen = s.flags.w > 0.5;

      let above = smoothstep(-0.12, 0.02, s_el);
      let s_rn = clamp(1.0 - max(s_el, -0.08) / (PI * 0.5), 0.0, 1.09);
      let s_pos = vec2<f32>(sin(s_az) * s_rn, cos(s_az) * s_rn) * dome_radius;
      let dp = p - s_pos;
      let dist = length(dp);

      if (above > 0.01) {
        if (!is_flying) {
          // SOLAR_CORONA: dynamic angular diameter disc + limb darkening + corona glow
          let disc_r = clamp(s_ang * 2.15 + 0.026, 0.028, 0.165);
          let glow_r = disc_r * 5.2;

          // Broad atmospheric Mie scattering halo around close sun
          let mie = exp(-dist / max(glow_r * 0.52, 0.04)) * (0.28 + heat_t * 0.38);
          color += vec3<f32>(0.86, 0.60, 0.28) * mie * above;

          // Corona rays shimmer
          let ang = atan2(dp.y, dp.x);
          let rays = 0.88 + 0.12 * sin(ang * 8.0 + time * 0.9 + f32(i) * 2.1);
          let corona = exp(-max(0.0, dist - disc_r * 0.85) / (disc_r * 0.95)) * rays;
          color += vec3<f32>(0.92, 0.72, 0.42) * corona * 0.68 * above;

          // Crisp solar disc with limb darkening
          if (dist < disc_r) {
            let mu = sqrt(max(0.0, 1.0 - (dist * dist) / (disc_r * disc_r)));
            let gran = 0.92 + 0.08 * fbm(dp * 48.0 + vec2<f32>(time * 0.25, f32(i)));
            let limb_col = mix(vec3<f32>(0.85, 0.48, 0.20), vec3<f32>(1.0, 0.97, 0.88), pow(mu, 0.55));
            let core_alpha = smoothstep(disc_r, disc_r * 0.86, dist);
            color = mix(color, limb_col * gran, core_alpha * above);
          }
        } else {
          // FLYING_STAR: razor-sharp collapsed silver pinpoint + 4-point polarization diffraction spikes
          let core = exp(-dist * 92.0) * 1.45;
          let halo = exp(-dist * 16.0) * 0.32;
          let spike_h = exp(-abs(dp.y) * 240.0) * exp(-abs(dp.x) * 18.0);
          let spike_v = exp(-abs(dp.x) * 240.0) * exp(-abs(dp.y) * 18.0);
          let twinkle = 0.84 + 0.16 * sin(time * 7.5 + f32(i) * 4.7);
          let star_col = vec3<f32>(0.82, 0.91, 1.0);
          color += star_col * (core + halo + (spike_h + spike_v) * 0.72 * twinkle) * above;
        }

        // Eclipse occlusion ring cue
        if (is_eclipsed) {
          let er = smoothstep(0.004, 0.001, abs(dist - 0.056));
          color = mix(color, vec3<f32>(0.77, 0.60, 0.36), er * 0.85);
        }

        // Stationary omen ("飞星不动") radial hazard reticle in ember red (#B84A39)
        if (is_omen) {
          let pulse = 0.62 + 0.38 * sin(time * 5.2);
          let r1 = smoothstep(0.0038, 0.0009, abs(dist - 0.068));
          let r2 = smoothstep(0.0032, 0.0008, abs(dist - 0.098));
          let ang = atan2(dp.y, dp.x);
          let dash = step(0.0, sin(ang * 8.0 + time * 1.1));
          let ticks = smoothstep(0.0032, 0.0008, min(abs(dp.x), abs(dp.y))) *
                      step(0.048, dist) * step(dist, 0.116);
          let omen_col = vec3<f32>(0.722, 0.290, 0.224); // #B84A39
          color = mix(color, omen_col, clamp((r1 + r2 * dash * 0.8 + ticks * 0.9) * pulse, 0.0, 0.95));
        }
      }
    }

    // 30 x 30 (+ 100 escort) synchronous-orbit Exodus star array near upper zenith
    let ships_completed = u.exodus_state.x;
    let fleet_ignited = u.exodus_state.y;
    if (ships_completed > 0.5 && fleet_ignited > 0.5) {
      // Dawn radiance washing the horizon when 1,000 miniature suns ignite
      let dawn_mix = (0.28 + 0.24 * (1.0 - clamped_r)) * (0.94 + 0.06 * sin(time * 2.1));
      color = mix(color, vec3<f32>(0.96, 0.84, 0.58), dawn_mix);
    }
    color += render_exodus_array(p, dome_radius, time, ships_completed, fleet_ignited);

    // 3-stage freezing snow overlay
    color += render_snow_layer(in.uv, time, snow_phase);

    // Subtle red EXIT doorway omen vignette around horizon when exit_portal_active
    if (exit_active > 0.5) {
      let exit_pulse = 0.55 + 0.45 * sin(time * 3.1);
      let vig = smoothstep(0.68, 1.0, rn) * exit_pulse;
      color = mix(color, vec3<f32>(0.722, 0.290, 0.224), vig * 0.42);
    }

    // Horizon clip mask with crisp brass bezel ring
    let dome_mask = smoothstep(1.015, 0.996, rn);
    color *= dome_mask;
    color += vec3<f32>(0.032, 0.042, 0.065) * (1.0 - dome_mask);

    let bezel = smoothstep(0.007, 0.001, abs(rn - 1.0));
    let outer_ring = smoothstep(0.0035, 0.0008, abs(rn - 1.045));
    color = mix(color, vec3<f32>(0.549, 0.416, 0.239), bezel * 0.85);       // #8C6A3D
    color = mix(color, vec3<f32>(0.145, 0.180, 0.247), outer_ring * 0.9);   // #252E3F

    // Horizon compass degree ticks (every 15 deg)
    let az_h = atan2(p.x, p.y);
    let tick_mod = abs(sin(az_h * 12.0));
    let major_mod = abs(sin(az_h * 2.0));
    let minor_tick = smoothstep(0.04, 0.008, tick_mod) * step(1.0, rn) * step(rn, 1.028);
    let major_tick = smoothstep(0.025, 0.005, major_mod) * step(0.975, rn) * step(rn, 1.045);
    color += vec3<f32>(0.769, 0.604, 0.357) * (minor_tick * 0.28 + major_tick * 0.65); // #C49A5B
  }

  return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
