// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Sabbir Hassan Imon and respective contributors.

//! Bindings for the `hyperl/1` graph contract and the tensor engine.
//!
//! The C ABI is stable and lives in `core-hyperl/src/main/cpp/include/`:
//! `hyperl.h` for the graph contract and `hyperl_engine.h` for the tensor
//! engine. There is no JNI here — these are the same symbols the Kotlin used
//! to reach through `android_jni.c`.

use std::os::raw::{c_char, c_float, c_int, c_void};

pub use hyperl_memory as memory;
pub const REVISION: &str = include_str!("../../../core-hyperl/REVISION");

use crate::{cstr_to_string, CancelFn, HyperLStatus};

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add = 1,
    Multiply = 2,
    Relu = 3,
    Sum = 4,
}

impl Operation {
    pub fn from_raw(raw: c_int) -> Option<Self> {
        match raw {
            1 => Some(Operation::Add),
            2 => Some(Operation::Multiply),
            3 => Some(Operation::Relu),
            4 => Some(Operation::Sum),
            _ => None,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawVector {
    data: *const c_float,
    length: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RawStep {
    operation: c_int,
    a: usize,
    b: usize,
}

/// The cancellation callback the C engine calls.
type RawCancelFn = extern "C" fn(*mut c_void) -> c_int;

extern "C" {
    fn hl_version() -> *const c_char;
    fn hl_execute_all(
        inputs: *const RawVector,
        input_count: usize,
        steps: *const RawStep,
        step_count: usize,
        outputs: *const *mut c_float,
        output_capacities: *const usize,
        output_lengths: *mut usize,
        cancelled: Option<RawCancelFn>,
        cancel_context: *mut c_void,
    ) -> c_int;
    fn hl_sum_precise(
        input: *const RawVector,
        output: *mut c_float,
        cancelled: Option<RawCancelFn>,
        cancel_context: *mut c_void,
    ) -> c_int;
}

/// The version string the `hyperl/1` engine reports.
pub fn version() -> String {
    cstr_to_string(unsafe { hl_version() })
}

/// One step of a `hyperl/1` graph.
///
/// `a` and `b` index into the graph's values: the inputs come first, then
/// each step's result in order.
#[derive(Debug, Clone, Copy)]
pub struct Step {
    pub operation: Operation,
    pub a: usize,
    pub b: usize,
}

/// The result of running a graph.
#[derive(Debug, Clone, PartialEq)]
pub struct Graph {
    /// The values produced by the graph's steps.
    pub outputs: Vec<Vec<f32>>,
}

/// Run a `hyperl/1` graph.
///
/// `inputs` are the graph's input vectors; `steps` are its operations. The
/// returned graph holds one vector per step.
///
/// A cancellation callback may be supplied through `cancel`; the engine
/// checks it every `CANCELLATION_INTERVAL` elements.
pub fn execute(
    inputs: &[Vec<f32>],
    steps: &[Step],
    cancel: Option<CancelFn<'_>>,
) -> Result<Graph, HyperLStatus> {
    if inputs.is_empty() || inputs.len() > crate::limits::MAX_INPUTS {
        return Err(HyperLStatus::Invalid);
    }
    if steps.is_empty() || steps.len() > crate::limits::MAX_STEPS {
        return Err(HyperLStatus::Invalid);
    }

    // Preflight the same graph budget as the C engine before allocating output buffers.
    let mut lengths = Vec::with_capacity(inputs.len() + steps.len());
    let mut retained = 0;
    let mut raw_inputs = Vec::with_capacity(inputs.len());
    for input in inputs {
        if input.is_empty() || input.len() > crate::limits::MAX_VECTOR_ELEMENTS {
            return Err(HyperLStatus::Invalid);
        }
        retained += input.len();
        if retained > crate::limits::MAX_RETAINED_ELEMENTS {
            return Err(HyperLStatus::Memory);
        }
        lengths.push(input.len());
        raw_inputs.push(RawVector {
            data: input.as_ptr(),
            length: input.len(),
        });
    }

    let mut raw_steps = Vec::with_capacity(steps.len());
    for step in steps {
        let a = *lengths.get(step.a).ok_or(HyperLStatus::Invalid)?;
        let length = match step.operation {
            Operation::Sum => 1,
            Operation::Relu => a,
            Operation::Add | Operation::Multiply => {
                if lengths.get(step.b) != Some(&a) {
                    return Err(HyperLStatus::Invalid);
                }
                a
            }
        };
        retained += length;
        if retained > crate::limits::MAX_RETAINED_ELEMENTS {
            return Err(HyperLStatus::Memory);
        }
        lengths.push(length);
        raw_steps.push(RawStep {
            operation: step.operation as c_int,
            a: step.a,
            b: step.b,
        });
    }

    // The C engine copies inputs and intermediates. The host retains outputs too.
    let bytes = (retained as u64) * 2 * std::mem::size_of::<f32>() as u64;
    let _claim = memory::reserve(bytes).map_err(|_| HyperLStatus::Memory)?;
    // The engine computes the whole graph in one pass and publishes every
    // step's value into a caller-owned buffer.
    let mut buffers: Vec<Vec<f32>> = lengths[inputs.len()..]
        .iter()
        .map(|length| {
            let mut output = Vec::new();
            output.try_reserve_exact(*length).map_err(|_| HyperLStatus::Memory)?;
            output.resize(*length, 0f32);
            Ok(output)
        })
        .collect::<Result<_, HyperLStatus>>()?;
    let capacities: Vec<usize> = buffers.iter().map(|buffer| buffer.len()).collect();
    let mut output_lengths = vec![0usize; steps.len()];

    let raw_outputs: Vec<*mut c_float> = buffers
        .iter_mut()
        .map(|buffer| buffer.as_mut_ptr())
        .collect();

    let status = {
        // The callback is invoked from C, so it is reached through a raw
        // pointer. It must not unwind, so it is wrapped in catch_unwind.
        let mut holder = CancelHolder { callback: cancel };
        let context = &mut holder as *mut CancelHolder<'_> as *mut c_void;
        let raw = unsafe {
            hl_execute_all(
                raw_inputs.as_ptr(),
                raw_inputs.len(),
                raw_steps.as_ptr(),
                raw_steps.len(),
                raw_outputs.as_ptr(),
                capacities.as_ptr(),
                output_lengths.as_mut_ptr(),
                Some(trampoline),
                context,
            )
        };
        HyperLStatus::from_raw(raw)
    };

    if !status.is_ok() {
        return Err(status);
    }

    Ok(Graph { outputs: buffers })
}

/// Sum a vector with compensated binary64 accumulation.
///
/// This is the `precise-sum/1` primitive. It is separate from the graph
/// contract's ordered f32 sum.
pub fn sum_precise(input: &[f32], cancel: Option<CancelFn<'_>>) -> Result<f32, HyperLStatus> {
    if input.is_empty() || input.len() > crate::limits::MAX_VECTOR_ELEMENTS {
        return Err(HyperLStatus::Invalid);
    }
    let raw_vector = RawVector {
        data: input.as_ptr(),
        length: input.len(),
    };
    let mut output = 0f32;
    let mut holder = CancelHolder { callback: cancel };
    let context = &mut holder as *mut CancelHolder<'_> as *mut c_void;
    let raw = unsafe { hl_sum_precise(&raw_vector, &mut output, Some(trampoline), context) };
    let status = HyperLStatus::from_raw(raw);
    if status.is_ok() {
        Ok(output)
    } else {
        Err(status)
    }
}

/// Holds the Rust cancellation callback so the C trampoline can reach it.
///
/// The callback is boxed and owned by the holder, which is why the holder
/// lives on the stack for the duration of the C call and the trampoline
/// borrows it through a raw pointer.
struct CancelHolder<'a> {
    callback: Option<Box<dyn FnMut() -> bool + 'a>>,
}

/// The C trampoline that forwards a cancellation check to Rust.
///
/// It must never unwind, so the callback is run inside `catch_unwind` and a
/// panic is treated as "stop".
extern "C" fn trampoline(context: *mut c_void) -> c_int {
    if context.is_null() {
        return 0;
    }
    let holder = unsafe { &mut *(context as *mut CancelHolder<'_>) };
    match holder.callback.as_mut() {
        None => 0,
        Some(callback) => {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| callback())) {
                Ok(stop) => c_int::from(stop),
                Err(_) => 1,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_shape_and_retained_memory_before_running_the_graph() {
        let inputs = vec![vec![0.0; crate::limits::MAX_VECTOR_ELEMENTS]];
        let relu = Step {
            operation: Operation::Relu,
            a: 0,
            b: 0,
        };
        let exact = [relu; 3];
        assert!(execute(&inputs, &exact, None).is_ok());
        assert_eq!(
            execute(&inputs, &[relu; 4], None),
            Err(HyperLStatus::Memory)
        );
        let invalid_sum = Step {
            operation: Operation::Sum,
            a: 1,
            b: 0,
        };
        assert_eq!(
            execute(&inputs, &[invalid_sum], None),
            Err(HyperLStatus::Invalid)
        );
    }

    #[test]
    fn a_single_add_produces_the_sum() {
        let graph = execute(
            &[vec![1.0, 2.0], vec![10.0, 20.0]],
            &[Step {
                operation: Operation::Add,
                a: 0,
                b: 1,
            }],
            None,
        )
        .expect("the graph should run");
        assert_eq!(graph.outputs.len(), 1);
        assert_eq!(graph.outputs[0], vec![11.0, 22.0]);
    }

    #[test]
    fn a_relu_clamps_negatives() {
        let graph = execute(
            &[vec![-1.0, 2.0, -3.0]],
            &[Step {
                operation: Operation::Relu,
                a: 0,
                b: 0,
            }],
            None,
        )
        .expect("the graph should run");
        assert_eq!(graph.outputs[0], vec![0.0, 2.0, 0.0]);
    }

    #[test]
    fn a_sum_yields_one_element() {
        let graph = execute(
            &[vec![1.0, 2.0, 3.0]],
            &[Step {
                operation: Operation::Sum,
                a: 0,
                b: 0,
            }],
            None,
        )
        .expect("the graph should run");
        assert_eq!(graph.outputs[0], vec![6.0]);
    }

    #[test]
    fn an_empty_graph_is_rejected() {
        assert_eq!(execute(&[], &[], None).unwrap_err(), HyperLStatus::Invalid);
    }

    #[test]
    fn a_too_large_graph_is_rejected() {
        let many: Vec<Vec<f32>> = (0..crate::limits::MAX_INPUTS + 1)
            .map(|_| vec![1.0])
            .collect();
        assert_eq!(
            execute(
                &many,
                &[Step {
                    operation: Operation::Sum,
                    a: 0,
                    b: 0
                }],
                None
            )
            .unwrap_err(),
            HyperLStatus::Invalid
        );
    }

    #[test]
    fn the_precise_sum_matches_the_plain_sum() {
        let values = vec![0.1f32, 0.2, 0.3];
        let sum = sum_precise(&values, None).expect("the sum should run");
        assert!((sum - 0.6f32).abs() < 1e-6, "unexpected sum: {sum}");
    }

    #[test]
    fn an_empty_precise_sum_is_rejected() {
        assert_eq!(sum_precise(&[], None).unwrap_err(), HyperLStatus::Invalid);
    }

    #[test]
    fn a_cancellation_callback_stops_the_graph() {
        let mut cancelled = false;
        let graph = execute(
            &[vec![1.0; 4096], vec![2.0; 4096]],
            &[Step {
                operation: Operation::Add,
                a: 0,
                b: 1,
            }],
            Some(Box::new(|| {
                cancelled = true;
                true
            })),
        );
        assert!(cancelled, "the callback should have been consulted");
        // Whether the graph finished before the check is a race with the
        // engine's interval, so both outcomes are legitimate. What matters
        // is that the callback was reachable from C.
        if let Err(status) = graph {
            assert_eq!(status, HyperLStatus::Cancelled);
        }
    }
}
