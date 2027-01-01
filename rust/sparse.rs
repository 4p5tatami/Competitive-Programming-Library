/// A sparse table for inclusive queries with an associative, idempotent merge.
/// The input has an unused element at index zero and at least one data element.
pub struct SparseTable<T, F>
where
    T: Copy,
    F: Fn(T, T) -> T,
{
    table: Vec<Vec<T>>,
    merge: F,
}

impl<T, F> SparseTable<T, F>
where
    T: Copy,
    F: Fn(T, T) -> T,
{
    pub fn new(a: &[T], merge: F) -> Self {
        let n = a.len() - 1; // 1-indexed
        let k = n.ilog2() as usize + 1;

        let mut table = vec![vec![a[1]; k]; n + 1];

        for i in 1..=n {
            table[i][0] = a[i];
        }

        for j in 1..k {
            for i in 1..=n - (1 << j) + 1 {
                table[i][j] = merge(table[i][j - 1], table[i + (1 << (j - 1))][j - 1]);
            }
        }

        Self { table, merge }
    }

    pub fn query(&self, l: usize, r: usize) -> T {
        let k = (r - l + 1).ilog2() as usize;

        (self.merge)(self.table[l][k], self.table[r - (1 << k) + 1][k])
    }
}
