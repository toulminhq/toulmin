//! Port of toulminpy/tests/test_evaluate.py.
//!
//! Skipped: test_none_ctx (Rust `evaluate` takes `&Rc<dyn Context>`; a null ctx cannot be passed).

use std::any::Any;
use std::error::Error as StdError;
use std::rc::Rc;

use toulmin::{Context, ErrorKind, Graph, MapContext, Spec};

fn ctx() -> Rc<dyn Context> {
    Rc::new(MapContext::new())
}

// test_evaluate.py::test_single_warrant
#[test]
fn test_single_warrant() {
    let g = Graph::new("test");
    g.rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let results = g.evaluate(&ctx(), None).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].verdict, 1.0);
}

// test_evaluate.py::test_warrant_counter
#[test]
fn test_warrant_counter() {
    let g = Graph::new("test");
    let w = g
        .rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let r = g
        .counter(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    r.attacks(&w).unwrap();
    let results = g.evaluate(&ctx(), None).unwrap();
    assert_eq!(results[0].verdict, 0.0);
}

// test_evaluate.py::test_compensation_chain
#[test]
fn test_compensation_chain() {
    let g = Graph::new("test");
    let w = g
        .rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let r = g
        .counter(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let d = g
        .except(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    r.attacks(&w).unwrap();
    d.attacks(&r).unwrap();
    let results = g.evaluate(&ctx(), None).unwrap();
    // except gates the counter to -1 -> full compensation, warrant = 1.0
    assert_eq!(results[0].verdict, 1.0);
}

// test_evaluate.py::test_diamond_dag
#[test]
fn test_diamond_dag() {
    let g = Graph::new("test");
    let w = g
        .rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let r1 = g
        .counter(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let r2 = g
        .counter(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let d = g
        .except(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    r1.attacks(&w).unwrap();
    r2.attacks(&w).unwrap();
    d.attacks(&r1).unwrap();
    d.attacks(&r2).unwrap();
    let results = g.evaluate(&ctx(), None).unwrap();
    // the defeater gates both counters to -1 -> warrant stays 1.0
    assert_eq!(results[0].verdict, 1.0);
}

// test_evaluate.py::test_inactive_rule
#[test]
fn test_inactive_rule() {
    let g = Graph::new("test");
    g.rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((false, None)))
        .unwrap();
    let results = g.evaluate(&ctx(), None).unwrap();
    assert_eq!(results.len(), 0);
}

// test_evaluate.py::test_cycle_detection
#[test]
fn test_cycle_detection() {
    let g = Graph::new("test");
    let a = g
        .rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let b = g
        .counter(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    a.attacks(&b).unwrap();
    b.attacks(&a).unwrap();
    let err = g.evaluate(&ctx(), None).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Cycle);
    assert!(err.to_string().contains("cycle"), "{err}");
}

type Out = Result<(bool, Option<Rc<dyn Any>>), Box<dyn StdError>>;

fn bad_fn(_: &dyn Context, _: &[Rc<dyn Spec>]) -> Out {
    Err("boom".into())
}

// test_evaluate.py::test_rule_exception
#[test]
fn test_rule_exception() {
    let g = Graph::new("test");
    g.rule(bad_fn).unwrap();
    let err = g.evaluate(&ctx(), None).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Rule);
    assert!(err.to_string().contains("boom"), "{err}");
}

// test_evaluate.py::test_qualifier_zero
#[test]
fn test_qualifier_zero() {
    let g = Graph::new("test");
    g.rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap()
        .qualifier(0.0)
        .unwrap();
    let results = g.evaluate(&ctx(), None).unwrap();
    assert_eq!(results[0].verdict, -1.0);
}

// test_evaluate.py::test_evaluate_idempotent
#[test]
fn test_evaluate_idempotent() {
    let g = Graph::new("test");
    g.rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let r1 = g.evaluate(&ctx(), None).unwrap();
    let r2 = g.evaluate(&ctx(), None).unwrap();
    assert_eq!(r1[0].verdict, r2[0].verdict);
}
