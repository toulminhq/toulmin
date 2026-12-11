use std::collections::HashMap;
use std::rc::Rc;

use crate::graph::Graph;

/// 실행 간선(`Rule::run`)으로 이은 그래프들에서 순환을 3색 DFS로 찾는다.
/// 그래프 정체성(포인터)으로 키잉하므로 다이아몬드 DAG는 허용한다.
pub(crate) fn detect_run_cycle(root: &Graph) -> Option<String> {
    const GRAY: u8 = 1;
    const BLACK: u8 = 2;
    let mut color: HashMap<*const (), u8> = HashMap::new();

    fn key(g: &Graph) -> *const () {
        Rc::as_ptr(&g.inner) as *const ()
    }

    fn dfs(g: &Graph, color: &mut HashMap<*const (), u8>) -> Option<String> {
        color.insert(key(g), GRAY);
        let subs: Vec<Graph> = g
            .inner
            .borrow()
            .rules
            .iter()
            .filter_map(|r| r.run_graph.clone())
            .collect();
        for sub in subs {
            match color.get(&key(&sub)) {
                Some(&GRAY) => {
                    let name = sub.inner.borrow().name.clone();
                    return Some(format!("run cycle detected at graph \"{name}\""));
                }
                None => {
                    if let Some(e) = dfs(&sub, color) {
                        return Some(e);
                    }
                }
                _ => {}
            }
        }
        color.insert(key(g), BLACK);
        None
    }

    dfs(root, &mut color)
}
