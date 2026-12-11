//! Port of toulminpy/tests/test_trace.py.

use std::any::Any;
use std::rc::Rc;

use toulmin::{Context, EvalOption, Graph, MapContext, Spec};

fn ctx() -> Rc<dyn Context> {
    Rc::new(MapContext::new())
}

fn ev(s: &'static str) -> Option<Rc<dyn Any>> {
    Some(Rc::new(s))
}

// test_trace.py::test_trace_entries
#[test]
fn test_trace_entries() {
    let g = Graph::new("test");
    let w = g
        .rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, ev("warrant-ev"))))
        .unwrap();
    let r = g
        .counter(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, ev("counter-ev"))))
        .unwrap();
    r.attacks(&w).unwrap();
    let opt = EvalOption {
        trace: true,
        ..EvalOption::default()
    };
    let results = g.evaluate(&ctx(), Some(&opt)).unwrap();
    assert_eq!(results[0].trace.len(), 2);
    assert_eq!(results[0].trace[0].role, "rule");
    assert_eq!(results[0].trace[1].role, "counter");
    assert!(results[0].trace[0].activated);
}

// test_trace.py::test_duration
#[test]
fn test_duration() {
    let g = Graph::new("test");
    g.rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let opt = EvalOption {
        duration: true,
        ..EvalOption::default()
    };
    let results = g.evaluate(&ctx(), Some(&opt)).unwrap();
    assert!(!results[0].trace.is_empty());
    // Duration is unsigned, so `>= 0` holds by type once it is present.
    assert!(results[0].trace[0].duration.is_some());
}

// test_trace.py::test_inactive_in_trace
#[test]
fn test_inactive_in_trace() {
    let g = Graph::new("test");
    let w = g
        .rule(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((true, None)))
        .unwrap();
    let r = g
        .counter(|_: &dyn Context, _: &[Rc<dyn Spec>]| Ok((false, None)))
        .unwrap();
    r.attacks(&w).unwrap();
    let opt = EvalOption {
        trace: true,
        ..EvalOption::default()
    };
    let results = g.evaluate(&ctx(), Some(&opt)).unwrap();
    assert_eq!(results[0].trace.len(), 2);
    assert!(!results[0].trace[1].activated);
}
