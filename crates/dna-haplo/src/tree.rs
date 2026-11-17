//! A lineage tree as parent links, and the choice of the branch that fits a file best.

/// Branches numbered in preorder: every parent comes before its children.
pub struct Tree {
    pub parent: Vec<Option<u32>>,
    pub children: Vec<Vec<u32>>,
    pub depth: Vec<u32>,
}

impl Tree {
    pub fn new(parent: Vec<Option<u32>>) -> Tree {
        let n = parent.len();
        let mut children = vec![Vec::new(); n];
        let mut depth = vec![0u32; n];
        for (i, p) in parent.iter().enumerate() {
            if let Some(p) = *p {
                children[p as usize].push(i as u32);
                depth[i] = depth[p as usize] + 1;
            }
        }
        Tree { parent, children, depth }
    }

    pub fn len(&self) -> usize {
        self.parent.len()
    }

    pub fn is_empty(&self) -> bool {
        self.parent.is_empty()
    }

    /// From the root to `n`, both included.
    pub fn path(&self, n: u32) -> Vec<u32> {
        let mut v = vec![n];
        let mut c = n;
        while let Some(p) = self.parent[c as usize] {
            v.push(p);
            c = p;
        }
        v.reverse();
        v
    }

    pub fn lca(&self, mut a: u32, mut b: u32) -> u32 {
        while self.depth[a as usize] > self.depth[b as usize] {
            a = self.parent[a as usize].unwrap_or(a);
        }
        while self.depth[b as usize] > self.depth[a as usize] {
            b = self.parent[b as usize].unwrap_or(b);
        }
        while a != b {
            match (self.parent[a as usize], self.parent[b as usize]) {
                (Some(x), Some(y)) => {
                    a = x;
                    b = y;
                }
                _ => break,
            }
        }
        a
    }

    /// `a` is `b` or one of its ancestors.
    pub fn is_ancestor(&self, a: u32, b: u32) -> bool {
        let mut c = b;
        loop {
            if c == a {
                return true;
            }
            match self.parent[c as usize] {
                Some(p) => c = p,
                None => return false,
            }
        }
    }

    /// The branch with the highest score. When several share it, their closest common
    /// ancestor: the file cannot tell them apart, so it only reaches that far.
    pub fn best(&self, score: &[i64]) -> (u32, i64, bool) {
        let max = score.iter().copied().max().unwrap_or(0);
        let mut best: Option<u32> = None;
        let mut tied_apart = false;
        for (i, &s) in score.iter().enumerate() {
            if s == max {
                best = Some(match best {
                    None => i as u32,
                    Some(b) => {
                        let l = self.lca(b, i as u32);
                        // Two tied branches where neither contains the other: a real conflict
                        // when both have evidence of their own (decided by the caller).
                        if l != b && l != i as u32 {
                            tied_apart = true;
                        }
                        l
                    }
                });
            }
        }
        (best.unwrap_or(0), max, tied_apart)
    }

    /// Up to `k` branches outside the line of `best` (neither its ancestors nor its
    /// descendants) with the highest scores, one per lineage.
    pub fn alternatives(&self, score: &[i64], best: u32, k: usize) -> Vec<u32> {
        let mut order: Vec<u32> = (0..self.len() as u32).collect();
        order.sort_by_key(|&i| (std::cmp::Reverse(score[i as usize]), self.depth[i as usize]));
        let mut out: Vec<u32> = Vec::new();
        for i in order {
            if out.len() >= k {
                break;
            }
            if self.is_ancestor(i, best) || self.is_ancestor(best, i) {
                continue;
            }
            if out.iter().any(|&o| self.is_ancestor(o, i) || self.is_ancestor(i, o)) {
                continue;
            }
            if score[i as usize] <= 0 {
                break;
            }
            out.push(i);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Tree;

    //      0
    //    1   2
    //   3 4    5
    fn t() -> Tree {
        Tree::new(vec![None, Some(0), Some(0), Some(1), Some(1), Some(2)])
    }

    #[test]
    fn paths_and_ancestors() {
        let t = t();
        assert_eq!(t.path(4), vec![0, 1, 4]);
        assert_eq!(t.lca(3, 4), 1);
        assert_eq!(t.lca(3, 5), 0);
        assert!(t.is_ancestor(1, 3));
        assert!(!t.is_ancestor(3, 1));
    }

    #[test]
    fn ties_go_to_the_common_ancestor() {
        let t = t();
        // 1 and its unread children tie: the answer is 1.
        assert_eq!(t.best(&[0, 3, 0, 3, 3, 0]), (1, 3, false));
        // Two sister branches with the same evidence: their parent, flagged as a conflict.
        assert_eq!(t.best(&[0, 2, 0, 3, 3, 0]), (1, 3, true));
        // A clear winner.
        assert_eq!(t.best(&[0, 3, 0, 4, 3, 0]).0, 3);
        assert_eq!(t.alternatives(&[0, 3, 2, 4, 3, 1], 3, 2), vec![4, 2]);
    }
}
