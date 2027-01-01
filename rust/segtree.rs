/// A 1-indexed segment tree with point updates and inclusive range queries.
/// Build from a slice with an unused element at index zero. Requires `n > 0`.
pub struct SegTree<T, F> {
    t: Vec<T>,
    n: usize,
    id: T,
    merge: F,
}

impl<T, F> SegTree<T, F>
where
    T: Copy,
    F: Fn(T, T) -> T,
{
    pub fn new(n: usize, id: T, merge: F) -> Self {
        Self {
            t: vec![id; 4 * n + 5],
            n,
            id,
            merge,
        }
    }

    fn build_rec(&mut self, a: &[T], v: usize, tl: usize, tr: usize) {
        if tl == tr {
            self.t[v] = a[tl];
            return;
        }

        let tm = (tl + tr) / 2;

        self.build_rec(a, v * 2, tl, tm);
        self.build_rec(a, v * 2 + 1, tm + 1, tr);

        self.t[v] = (self.merge)(self.t[v * 2], self.t[v * 2 + 1]);
    }

    pub fn build(&mut self, a: &[T]) {
        self.build_rec(a, 1, 1, self.n);
    }

    fn update_rec(&mut self, v: usize, tl: usize, tr: usize, pos: usize, val: T) {
        if tl == tr {
            self.t[v] = val;
            return;
        }

        let tm = (tl + tr) / 2;

        if pos <= tm {
            self.update_rec(v * 2, tl, tm, pos, val);
        } else {
            self.update_rec(v * 2 + 1, tm + 1, tr, pos, val);
        }

        self.t[v] = (self.merge)(self.t[v * 2], self.t[v * 2 + 1]);
    }

    pub fn update(&mut self, pos: usize, val: T) {
        self.update_rec(1, 1, self.n, pos, val);
    }

    fn query_rec(&self, v: usize, tl: usize, tr: usize, l: usize, r: usize) -> T {
        if l > tr || r < tl {
            return self.id;
        }

        if l <= tl && tr <= r {
            return self.t[v];
        }

        let tm = (tl + tr) / 2;

        let left = self.query_rec(v * 2, tl, tm, l, r);
        let right = self.query_rec(v * 2 + 1, tm + 1, tr, l, r);

        (self.merge)(left, right)
    }

    pub fn query(&self, l: usize, r: usize) -> T {
        self.query_rec(1, 1, self.n, l, r)
    }
}
