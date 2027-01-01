/// A 1-indexed segment tree with inclusive range updates and queries.
/// Build from a slice with an unused element at index zero. Requires `n > 0`.
pub struct LazySegtree<T, U, Merge, Apply, Compose>
where
    T: Copy,
    U: Copy + PartialEq,
{
    t: Vec<T>,
    lazy: Vec<U>,
    n: usize,

    id: T,
    lazy_id: U,

    merge: Merge,
    apply: Apply,
    // compose(f, g) returns f ∘ g:
    // apply g first, then apply f.
    compose: Compose,
}

impl<T, U, Merge, Apply, Compose> LazySegtree<T, U, Merge, Apply, Compose>
where
    T: Copy,
    U: Copy + PartialEq,
    Merge: Copy + Fn(T, T) -> T,
    Apply: Copy + Fn(T, U, usize) -> T,
    Compose: Copy + Fn(U, U) -> U,
{
    pub fn new(n: usize, id: T, lazy_id: U, merge: Merge, apply: Apply, compose: Compose) -> Self {
        Self {
            t: vec![id; 4 * n + 5],
            lazy: vec![lazy_id; 4 * n + 5],
            n,
            id,
            lazy_id,
            merge,
            apply,
            compose,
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

    fn push(&mut self, v: usize, tl: usize, tr: usize) {
        if self.lazy[v] == self.lazy_id {
            return;
        }

        self.t[v] = (self.apply)(self.t[v], self.lazy[v], tr - tl + 1);

        if tl != tr {
            self.lazy[v * 2] = (self.compose)(self.lazy[v], self.lazy[v * 2]);
            self.lazy[v * 2 + 1] = (self.compose)(self.lazy[v], self.lazy[v * 2 + 1]);
        }

        self.lazy[v] = self.lazy_id;
    }

    fn update_rec(&mut self, v: usize, tl: usize, tr: usize, l: usize, r: usize, val: U) {
        self.push(v, tl, tr);

        if l > tr || r < tl {
            return;
        }

        if l <= tl && tr <= r {
            self.lazy[v] = val;
            self.push(v, tl, tr);
            return;
        }

        let tm = (tl + tr) / 2;
        self.update_rec(v * 2, tl, tm, l, r, val);
        self.update_rec(v * 2 + 1, tm + 1, tr, l, r, val);

        self.t[v] = (self.merge)(self.t[v * 2], self.t[v * 2 + 1]);
    }

    pub fn update(&mut self, l: usize, r: usize, val: U) {
        self.update_rec(1, 1, self.n, l, r, val);
    }

    fn query_rec(&mut self, v: usize, tl: usize, tr: usize, l: usize, r: usize) -> T {
        self.push(v, tl, tr);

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

    pub fn query(&mut self, l: usize, r: usize) -> T {
        self.query_rec(1, 1, self.n, l, r)
    }
}
