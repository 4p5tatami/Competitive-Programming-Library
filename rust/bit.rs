use std::ops::{AddAssign, Sub};

/// A 1-indexed Fenwick tree.
#[derive(Clone, Debug)]
pub struct Bit<T> {
    sz: usize,
    bit: Vec<T>,
}

impl<T> Bit<T>
where
    T: Copy + Default + AddAssign + Sub<Output = T> + PartialOrd,
{
    pub fn new(sz: usize) -> Self {
        Self {
            sz,
            bit: vec![T::default(); sz + 1],
        }
    }

    /// Adds `val` at an index in `1..=sz`.
    pub fn update(&mut self, mut idx: usize, val: T) {
        assert!((1..=self.sz).contains(&idx));
        while idx <= self.sz {
            self.bit[idx] += val;
            idx += idx & (!idx + 1);
        }
    }

    /// Returns the sum through `idx`. Index zero gives the empty prefix.
    pub fn query_prefix(&self, mut idx: usize) -> T {
        let mut ret = T::default();
        while idx > 0 {
            ret += self.bit[idx];
            idx -= idx & (!idx + 1);
        }
        ret
    }

    /// Returns the sum over the inclusive range `[l, r]`, with `l >= 1`.
    pub fn query(&self, l: usize, r: usize) -> T {
        self.query_prefix(r) - self.query_prefix(l - 1)
    }

    /// Returns the first index whose prefix sum is at least `k`, or `sz + 1`.
    /// Requires nondecreasing prefix sums.
    pub fn lower_bound(&self, k: T) -> usize {
        let mut cur = 0;
        let mut sum = T::default();

        let mut jump = self.sz.isolate_highest_one();

        while jump > 0 {
            let next = cur + jump;
            if next <= self.sz {
                let mut cand = sum;
                cand += self.bit[next];

                if cand < k {
                    cur = next;
                    sum = cand;
                }
            }
            jump >>= 1;
        }

        cur + 1
    }
}
