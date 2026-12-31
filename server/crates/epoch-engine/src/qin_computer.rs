//! Canonical "Qin-1" (秦一号) human-formation computer netlist simulator.
//!
//! Strictly follows Chapter 18 Von Neumann flag-soldier specifications
//! (`white flag = 0`, `black flag = 1`):
//! - `LogicGateKind::Not` = 2 soldiers (1 input observer, 1 inverted output flagger)
//! - `And`, `Or`, `Nand`, `Nor`, `Xor`, `Xnor`, `TriState` = 3 soldiers each

use std::collections::{HashMap, VecDeque};

use protocol_wire::{CircuitEvalSummary, LogicGateKind, LogicGateSpec, SignalRef};

use crate::EpochEngineError;

/// Upper bound on simulated synchronous cycles per submission to protect server latency.
pub const MAX_EVAL_CYCLES: u32 = 10_000;
/// Upper bound on gate count per submitted netlist.
pub const MAX_GATES_PER_NETLIST: usize = 65_536;

/// Validates and evaluates a Qin-1 human-formation logic gate netlist.
///
/// Output gates (`is_output == true`) are assembled LSB-first in their declaration order
/// inside `gates` to compute both `output_bits` and `output_unsigned_value`.
pub fn simulate_qin1_circuit(
    formation_id: &str,
    register_width: u8,
    primary_inputs: &[u8],
    gates: &[LogicGateSpec],
    eval_cycles: u32,
) -> Result<CircuitEvalSummary, EpochEngineError> {
    if formation_id.trim().is_empty() {
        return Err(EpochEngineError::InvalidCircuitNetlist(
            "formation_id must not be empty".to_string(),
        ));
    }
    if register_width == 0 || register_width > 64 {
        return Err(EpochEngineError::InvalidCircuitNetlist(format!(
            "register_width must be in 1..=64, got {register_width}"
        )));
    }
    if gates.is_empty() {
        return Err(EpochEngineError::InvalidCircuitNetlist(
            "netlist must contain at least one logic gate".to_string(),
        ));
    }
    if gates.len() > MAX_GATES_PER_NETLIST {
        return Err(EpochEngineError::InvalidCircuitNetlist(format!(
            "netlist gate count {} exceeds maximum {}",
            gates.len(),
            MAX_GATES_PER_NETLIST
        )));
    }
    if eval_cycles == 0 || eval_cycles > MAX_EVAL_CYCLES {
        return Err(EpochEngineError::InvalidCircuitNetlist(format!(
            "eval_cycles must be in 1..={MAX_EVAL_CYCLES}, got {eval_cycles}"
        )));
    }

    for (idx, &bit) in primary_inputs.iter().enumerate() {
        if bit > 1 {
            return Err(EpochEngineError::InvalidCircuitNetlist(format!(
                "primary input {idx} must be binary (0 or 1), got {bit}"
            )));
        }
    }

    // Build gate index map and verify unique gate IDs, exact arities, and total soldier count.
    let mut gate_index_by_id: HashMap<u16, usize> = HashMap::with_capacity(gates.len());
    let mut total_soldiers: u32 = 0;
    let mut output_indices: Vec<usize> = Vec::new();

    for (idx, gate) in gates.iter().enumerate() {
        if gate_index_by_id.insert(gate.gate_id, idx).is_some() {
            return Err(EpochEngineError::InvalidCircuitNetlist(format!(
                "duplicate gate_id {}",
                gate.gate_id
            )));
        }
        let expected_arity = expected_input_arity(gate.kind);
        if gate.inputs.len() != expected_arity {
            return Err(EpochEngineError::InvalidCircuitNetlist(format!(
                "gate {} ({:?}) requires exactly {} input(s), got {}",
                gate.gate_id,
                gate.kind,
                expected_arity,
                gate.inputs.len()
            )));
        }
        total_soldiers = total_soldiers
            .checked_add(gate.kind.soldier_count())
            .ok_or_else(|| {
                EpochEngineError::InvalidCircuitNetlist(
                    "total soldier headcount overflowed u32".to_string(),
                )
            })?;
        if gate.is_output {
            output_indices.push(idx);
        }
    }

    if output_indices.is_empty() {
        return Err(EpochEngineError::InvalidCircuitNetlist(
            "netlist must mark at least one gate with is_output = true".to_string(),
        ));
    }

    // Validate all signal references and build DAG adjacency lists for Kahn topological sort.
    let mut in_degree = vec![0usize; gates.len()];
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); gates.len()];

    for (idx, gate) in gates.iter().enumerate() {
        for &sig in &gate.inputs {
            match sig {
                SignalRef::PrimaryInput(pi) => {
                    if (pi as usize) >= primary_inputs.len() {
                        return Err(EpochEngineError::InvalidCircuitNetlist(format!(
                            "gate {} references out-of-range PrimaryInput({}) (len={})",
                            gate.gate_id,
                            pi,
                            primary_inputs.len()
                        )));
                    }
                }
                SignalRef::GateOutput(src_gid) => {
                    let &src_idx = gate_index_by_id.get(&src_gid).ok_or_else(|| {
                        EpochEngineError::InvalidCircuitNetlist(format!(
                            "gate {} references unknown GateOutput({})",
                            gate.gate_id, src_gid
                        ))
                    })?;
                    dependents[src_idx].push(idx);
                    in_degree[idx] += 1;
                }
                SignalRef::ConstBit(b) => {
                    if b > 1 {
                        return Err(EpochEngineError::InvalidCircuitNetlist(format!(
                            "gate {} has invalid ConstBit({}) (must be 0 or 1)",
                            gate.gate_id, b
                        )));
                    }
                }
            }
        }
    }

    // Attempt topological ordering (combinational DAG vs sequential feedback circuit).
    let mut queue = VecDeque::new();
    for (idx, &deg) in in_degree.iter().enumerate() {
        if deg == 0 {
            queue.push_back(idx);
        }
    }
    let mut topo_order = Vec::with_capacity(gates.len());
    while let Some(u) = queue.pop_front() {
        topo_order.push(u);
        for &v in &dependents[u] {
            in_degree[v] -= 1;
            if in_degree[v] == 0 {
                queue.push_back(v);
            }
        }
    }

    // Signal states: `Some(0)` = white flag, `Some(1)` = black flag, `None` = Tri-State Hi-Z.
    let mut gate_values: Vec<Option<u8>> = vec![Some(0); gates.len()];

    if topo_order.len() == gates.len() {
        // Pure combinational DAG: propagate through topological depth cleanly on every cycle.
        for _cycle in 0..eval_cycles {
            for &idx in &topo_order {
                let gate = &gates[idx];
                gate_values[idx] = eval_single_gate(gate, primary_inputs, &gate_index_by_id, &gate_values);
            }
        }
    } else {
        // Sequential circuit containing feedback loops: double-buffered synchronous evaluation.
        let mut next_values = gate_values.clone();
        for _cycle in 0..eval_cycles {
            for (idx, gate) in gates.iter().enumerate() {
                next_values[idx] =
                    eval_single_gate(gate, primary_inputs, &gate_index_by_id, &gate_values);
            }
            std::mem::swap(&mut gate_values, &mut next_values);
        }
    }

    // Assemble output bit vector (LSB-first in declaration order of `is_output` gates).
    let mut output_bits = Vec::with_capacity(output_indices.len());
    let mut output_unsigned_value: u64 = 0;

    for (bit_pos, &idx) in output_indices.iter().enumerate() {
        let bit = gate_values[idx].unwrap_or(0) & 1;
        output_bits.push(bit);
        if bit_pos < (register_width as usize) && bit_pos < 64 && bit == 1 {
            output_unsigned_value |= 1u64 << bit_pos;
        }
    }

    let soldier_faults_corrected =
        compute_reserve_troop_fault_corrections(formation_id, total_soldiers, eval_cycles);

    Ok(CircuitEvalSummary {
        formation_id: formation_id.to_string(),
        gate_count: gates.len() as u32,
        total_soldiers,
        output_bits,
        output_unsigned_value,
        soldier_faults_corrected,
    })
}

const fn expected_input_arity(kind: LogicGateKind) -> usize {
    match kind {
        LogicGateKind::Not => 1,
        LogicGateKind::And
        | LogicGateKind::Or
        | LogicGateKind::Nand
        | LogicGateKind::Nor
        | LogicGateKind::Xor
        | LogicGateKind::Xnor
        | LogicGateKind::TriState => 2,
    }
}

fn resolve_signal(
    sig: SignalRef,
    primary_inputs: &[u8],
    gate_index_by_id: &HashMap<u16, usize>,
    gate_values: &[Option<u8>],
) -> u8 {
    match sig {
        SignalRef::PrimaryInput(pi) => primary_inputs[pi as usize] & 1,
        SignalRef::GateOutput(gid) => {
            let idx = gate_index_by_id[&gid];
            gate_values[idx].unwrap_or(0) & 1
        }
        SignalRef::ConstBit(b) => b & 1,
    }
}

fn eval_single_gate(
    gate: &LogicGateSpec,
    primary_inputs: &[u8],
    gate_index_by_id: &HashMap<u16, usize>,
    gate_values: &[Option<u8>],
) -> Option<u8> {
    match gate.kind {
        LogicGateKind::Not => {
            let a = resolve_signal(gate.inputs[0], primary_inputs, gate_index_by_id, gate_values);
            Some(1 - a)
        }
        LogicGateKind::And => {
            let a = resolve_signal(gate.inputs[0], primary_inputs, gate_index_by_id, gate_values);
            let b = resolve_signal(gate.inputs[1], primary_inputs, gate_index_by_id, gate_values);
            Some(a & b)
        }
        LogicGateKind::Or => {
            let a = resolve_signal(gate.inputs[0], primary_inputs, gate_index_by_id, gate_values);
            let b = resolve_signal(gate.inputs[1], primary_inputs, gate_index_by_id, gate_values);
            Some(a | b)
        }
        LogicGateKind::Nand => {
            let a = resolve_signal(gate.inputs[0], primary_inputs, gate_index_by_id, gate_values);
            let b = resolve_signal(gate.inputs[1], primary_inputs, gate_index_by_id, gate_values);
            Some(1 - (a & b))
        }
        LogicGateKind::Nor => {
            let a = resolve_signal(gate.inputs[0], primary_inputs, gate_index_by_id, gate_values);
            let b = resolve_signal(gate.inputs[1], primary_inputs, gate_index_by_id, gate_values);
            Some(1 - (a | b))
        }
        LogicGateKind::Xor => {
            let a = resolve_signal(gate.inputs[0], primary_inputs, gate_index_by_id, gate_values);
            let b = resolve_signal(gate.inputs[1], primary_inputs, gate_index_by_id, gate_values);
            Some(a ^ b)
        }
        LogicGateKind::Xnor => {
            let a = resolve_signal(gate.inputs[0], primary_inputs, gate_index_by_id, gate_values);
            let b = resolve_signal(gate.inputs[1], primary_inputs, gate_index_by_id, gate_values);
            Some(1 - (a ^ b))
        }
        LogicGateKind::TriState => {
            let data = resolve_signal(gate.inputs[0], primary_inputs, gate_index_by_id, gate_values);
            let enable =
                resolve_signal(gate.inputs[1], primary_inputs, gate_index_by_id, gate_values);
            if enable == 1 {
                Some(data)
            } else {
                None
            }
        }
    }
}

/// Deterministic model of Chapter 18 reserve-troop fault replacement.
///
/// Tired flag-soldiers are replaced immediately by reserve troops and the cavalry bus
/// re-locks the cycle, preserving exact logical correctness while accounting for operational attrition.
fn compute_reserve_troop_fault_corrections(
    formation_id: &str,
    total_soldiers: u32,
    eval_cycles: u32,
) -> u32 {
    let soldier_cycles = (total_soldiers as u64).saturating_mul(eval_cycles as u64);
    let base_faults = soldier_cycles / 120;
    let hash_mix: u64 = formation_id
        .bytes()
        .fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let fatigue_bonus = if total_soldiers >= 15 && eval_cycles >= 4 {
        1 + (hash_mix % 2)
    } else {
        0
    };
    base_faults.saturating_add(fatigue_bonus).min(u32::MAX as u64) as u32
}
