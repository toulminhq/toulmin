/// 방향 그래프의 순환을 3색 DFS로 찾는다. `order`는 시작 노드 순서
/// (Python의 dict 삽입 순서), `adj[n]`은 n의 이웃이다. 순환이면 다시 만난
/// 노드 이름으로 `cycle detected at <name>`을 돌려준다.
pub(crate) fn detect_cycle(
    order: &[usize],
    adj: &[Vec<usize>],
    names: &[String],
) -> Option<String> {
    const WHITE: u8 = 0;
    const GRAY: u8 = 1;
    const BLACK: u8 = 2;
    let mut color = vec![WHITE; adj.len()];

    fn dfs(node: usize, adj: &[Vec<usize>], names: &[String], color: &mut [u8]) -> Option<String> {
        color[node] = GRAY;
        for &nb in &adj[node] {
            match color[nb] {
                GRAY => return Some(format!("cycle detected at {}", names[nb])),
                WHITE => {
                    if let Some(e) = dfs(nb, adj, names, color) {
                        return Some(e);
                    }
                }
                _ => {}
            }
        }
        color[node] = BLACK;
        None
    }

    for &n in order {
        if color[n] == WHITE {
            if let Some(e) = dfs(n, adj, names, &mut color) {
                return Some(e);
            }
        }
    }
    None
}
