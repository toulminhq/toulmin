//! rulecat — Toulmin 논증 모델 기반 규칙 엔진의 Rust 포트.
//!
//! 규칙은 함수, 예외는 그래프 간선이다. Go 코어(`toulmingo/pkg/toulmin`)와
//! Python·TypeScript·C 포트와 동작을 일치시킨다.
//!
//! verdict는 h-Categoriser로 계산하는 연속값 `[-1, +1]`이다:
//!
//! ```text
//! a       = (v + 1) / 2                              자기 적용도 (v = 규칙 함수의 verdict)
//! S       = Σ_반박  F · (v_j + 1) / 2                 반박(Counter): 분모
//! a_eff   = a · Π_예외 (1 − F · (v_j + 1) / 2)        예외(Except): 곱셈 게이트
//! raw     = q · a_eff / (1 + S)
//! verdict = 2 × raw − 1
//! ```
//!
//! ```
//! use std::rc::Rc;
//! use rulecat::{Context, Graph, MapContext};
//!
//! let g = Graph::new("api:access");
//! let auth = g.rule(|ctx: &dyn Context, _: &[Rc<dyn rulecat::Spec>]| {
//!     Ok((ctx.get("user").is_some(), None))
//! }).unwrap();
//! let blocked = g.counter(|ctx: &dyn Context, _: &[Rc<dyn rulecat::Spec>]| {
//!     Ok((ctx.get("blocked").is_some(), None))
//! }).unwrap();
//! blocked.attacks(&auth).unwrap();
//!
//! let ctx: Rc<dyn Context> = Rc::new(MapContext::new());
//! ctx.set("user", Rc::new("alice"));
//! let results = g.evaluate(&ctx, None).unwrap();
//! assert_eq!(results[0].verdict, 1.0);
//! ```

mod context;
mod detect_cycle;
mod detect_run_cycle;
mod error;
mod evaluate;
mod expectations;
mod format_float;
mod graph;
mod rule;
mod rule_id;
mod trace;
mod types;

pub use context::MapContext;
pub use error::{Error, ErrorKind};
pub use expectations::{no_result, verdict_above, verdict_at_most, verdict_between};
pub use graph::Graph;
pub use rule::Rule;
pub use trace::Trace;
pub use types::{
    find_spec, Context, EvalMethod, EvalOption, EvalResult, Expectation, IntoVerdict, NodeHandler,
    RuleFunc, RunResult, Spec, Strength, TestCase, TraceEntry,
};
