#include <bit>
#include <span>
#include <vector>

using namespace std;

template<typename T, typename F>
struct SparseTable{
    vector<vector<T>> table;
    F func;

    SparseTable(span<const T> a, F f): func(f){
        int n = a.size();
        int k = bit_width((unsigned)n);
        table.assign(k, vector<T>(n + 1));
        for(int i=1; i<=n; i++) table[i][0] = a[i - 1];
        for(int j=1; j<k; j++){
            for(int i=1; i+(1<<j)-1<=n; i++){
                table[j][i] = func(table[j - 1][i], table[j - 1][i + (1 << (j - 1))]);
            }
        }
    }

    T query(int l, int r){
        int len = bit_width(r - l + 1u) - 1;
        return func(table[len][l], table[len][r - (1 << len) + 1]);
    }
};
