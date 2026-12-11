use crate::types::{EvalResult, Expectation};

fn first(results: &[EvalResult]) -> Result<f64, String> {
    results
        .first()
        .map(|r| r.verdict)
        .ok_or_else(|| "expected at least one result".to_string())
}

/// 첫 결과의 verdict > v.
pub fn verdict_above(v: f64) -> Expectation {
    Box::new(move |results| {
        let got = first(results)?;
        if got <= v {
            return Err(format!("expected verdict > {v}, got {got}"));
        }
        Ok(())
    })
}

/// 첫 결과의 verdict <= v.
pub fn verdict_at_most(v: f64) -> Expectation {
    Box::new(move |results| {
        let got = first(results)?;
        if got > v {
            return Err(format!("expected verdict <= {v}, got {got}"));
        }
        Ok(())
    })
}

/// lo < 첫 결과의 verdict <= hi.
pub fn verdict_between(lo: f64, hi: f64) -> Expectation {
    Box::new(move |results| {
        let got = first(results)?;
        if got <= lo || got > hi {
            return Err(format!("expected {lo} < verdict <= {hi}, got {got}"));
        }
        Ok(())
    })
}

/// 결과가 0건.
pub fn no_result() -> Expectation {
    Box::new(|results| {
        if !results.is_empty() {
            return Err(format!("expected no results, got {}", results.len()));
        }
        Ok(())
    })
}
