#include <numeric>
#include <utility>
#include <vector>

using namespace std;

// Disjoint-set union for indices 0 through n.
class DSU {
    vector<int> par, sz;

public:
    DSU(int n) : par(n + 1), sz(n + 1, 1){
        iota(par.begin(), par.end(), 0);
    }

    int find(int u){
        if(u == par[u]) return u;
        return par[u] = find(par[u]);
    }

    void unite(int u, int v){
        u = find(u);
        v = find(v);
        if(u == v) return;
        if(sz[u] < sz[v]) swap(u, v);
        sz[u] += sz[v];
        par[v] = u;
    }
};
