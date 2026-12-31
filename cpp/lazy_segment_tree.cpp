#include <concepts>
#include <span>
#include <vector>

using namespace std;

template<typename F, typename R, typename... Args>
concept Fn = requires(const F& f, const Args&... args){
    { f(args...) } -> same_as<R>;
};

template<
    copyable T,
    copyable U,
    Fn<T, T, T> Merge,
    Fn<T, T, U, int> Apply,
    Fn<U, U, U> Compose
>
requires equality_comparable<U>
class segtree_lazy {
    vector<T> t;
    vector<U> lazy;
    int n;
    T id;
    U lazy_id;
    Merge merge;
    Apply apply;
    // compose(f, g) applies g first, then f.
    Compose compose;

    void build_rec(span<const T> a, int v, int tl, int tr){
        lazy[v] = lazy_id;
        if(tl == tr){
            t[v] = a[tl - 1];
            return;
        }

        auto tm = (tl + tr) / 2;
        build_rec(a, v * 2, tl, tm);
        build_rec(a, v * 2 + 1, tm + 1, tr);

        t[v] = merge(t[v * 2], t[v * 2 + 1]);
    }

    void push(int v, int tl, int tr){
        const U val = lazy[v];
        if(val == lazy_id) return;

        t[v] = apply(t[v], val, tr - tl + 1);
        if(tl != tr){
            lazy[v * 2] = compose(val, lazy[v * 2]);
            lazy[v * 2 + 1] = compose(val, lazy[v * 2 + 1]);
        }

        lazy[v] = lazy_id;
    }

    void update_rec(int v, int tl, int tr, int l, int r, const U& val){
        push(v, tl, tr);

        if(l > tr or r < tl) return;
        if(l <= tl and tr <= r){
            lazy[v] = val;
            push(v, tl, tr);
            return;
        }

        auto tm = (tl + tr) / 2;
        update_rec(v * 2, tl, tm, l, r, val);
        update_rec(v * 2 + 1, tm + 1, tr, l, r, val);

        t[v] = merge(t[v * 2], t[v * 2 + 1]);
    }

    T query_rec(int v, int tl, int tr, int l, int r){
        if(l > tr or r < tl) return id;

        push(v, tl, tr);

        if(l <= tl and tr <= r) return t[v];

        auto tm = (tl + tr) / 2;
        T left = query_rec(v * 2, tl, tm, l, r);
        T right = query_rec(v * 2 + 1, tm + 1, tr, l, r);

        return merge(left, right);
    }

public:
    segtree_lazy(int n, T id, U lazy_id, Merge merge, Apply apply, Compose compose)
        : n(n), id(id), lazy_id(lazy_id), merge(merge), apply(apply), compose(compose){
        t.assign(4ULL * n + 1, id);
        lazy.assign(4ULL * n + 1, lazy_id);
    }

    void build(span<const T> a){ build_rec(a, 1, 1, n); }

    void update(int l, int r, U val){ if(l <= r) update_rec(1, 1, n, l, r, val); }

    T query(int l, int r){ return (l > r) ? id : query_rec(1, 1, n, l, r); }

};
