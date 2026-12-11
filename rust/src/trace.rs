use std::fmt;
use std::rc::Rc;

use crate::types::{Context, TraceEntry};

/// 한 Run의 읽기 전용 뷰: 전 노드 entry(등록 순서) + ctx.
#[derive(Clone)]
pub struct Trace {
    nodes: Vec<TraceEntry>,
    ctx: Rc<dyn Context>,
}

impl Trace {
    pub(crate) fn new(nodes: Vec<TraceEntry>, ctx: Rc<dyn Context>) -> Self {
        Trace { nodes, ctx }
    }

    /// 전 노드(등록순).
    pub fn all(&self) -> &[TraceEntry] {
        &self.nodes
    }

    /// 짧은 이름으로 첫 노드를 찾는다.
    pub fn get(&self, name: &str) -> Option<&TraceEntry> {
        self.nodes.iter().find(|e| e.name == name)
    }

    /// 이 Run의 컨텍스트.
    pub fn ctx(&self) -> &Rc<dyn Context> {
        &self.ctx
    }
}

impl fmt::Debug for Trace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Trace").field("nodes", &self.nodes).finish()
    }
}
