/// A disjoint-set union for indices `0..=n`.
pub struct DSU {
    par: Vec<usize>,
    sz: Vec<usize>,
}

impl DSU {
    pub fn new(n: usize) -> Self {
        let par = (0..=n).collect::<Vec<usize>>();
        let sz = vec![1; n + 1];
        Self { par, sz }
    }
    pub fn find(&mut self, u: usize) -> usize {
        if self.par[u] != u {
            let parent = self.par[u];
            let root = self.find(parent);
            self.par[u] = root;
        }
        self.par[u]
    }
    pub fn union(&mut self, u: usize, v: usize) {
        let mut u = self.find(u);
        let mut v = self.find(v);
        if u != v {
            if self.sz[u] < self.sz[v] {
                std::mem::swap(&mut u, &mut v);
            }
            self.sz[u] += self.sz[v];
            self.par[v] = u;
        }
    }
}
