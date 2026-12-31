#include <concepts>
#include <span>
#include <vector>

using namespace std;

template<copyable T, typename F>
requires requires(const F& f, const T& a, const T& b){
    { f(a, b) } -> same_as<T>;
}
class segtree {
    vector<T> t;
    int n;
    T id;
    F merge;

    void build_rec(span<const T>a, int v, int tl, int tr){
        if(tl == tr){
            t[v] = a[tl - 1];
            return;
        }

        auto tm = (tl + tr) / 2;
        build_rec(a, v*2, tl, tm);
        build_rec(a, v*2 + 1, tm + 1, tr);

        t[v] = merge(t[v*2], t[v*2 + 1]);
    }

    void update_rec(int v, int tl, int tr, int pos, T val){
        if(tl == tr){
            t[v] = val;
            return;
        }

        auto tm = (tl + tr) / 2;
        if(pos <= tm) update_rec(v*2, tl, tm, pos, val);
        else update_rec(v*2 +1, tm + 1, tr, pos, val);

        t[v] = merge(t[v*2], t[v*2 + 1]);
    }

    T query_rec(int v, int tl, int tr, int l, int r){
        if(l > tr or r < tl) return id;

        if(l <= tl and tr <= r) return t[v];

        auto tm = (tl + tr) / 2;
        auto Lchild = query_rec(v*2, tl, tm, l, r);
        auto Rchild = query_rec(v*2+1, tm + 1, tr, l, r);

        return merge(Lchild, Rchild);
    }

public:
    segtree(int n, T id, F merge)
        : t(4*n + 1, id), n(n), id(id), merge(merge){}

    void build(span<const T>a){
        build_rec(a, 1, 1, n);
    }

    void update(int pos, T val){
        update_rec(1, 1, n, pos, val);
    }

    T query(int l, int r){
        return query_rec(1, 1, n, l, r);
    }

};
